//! Windows.Devices.Radios (Windows 10 and later). DeviceInformation.Id binds a
//! reviewed change to this radio. A friendly name is neither unique nor stable.
//! RequestAccessAsync runs only after Apply, never on a read or a preview.
use crate::Reading;
use serde_json::Value;
use std::{
    cell::Cell,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use windows::Devices::{
    Enumeration::DeviceInformation,
    Radios::{Radio, RadioAccessStatus, RadioKind, RadioState},
};

const ENUM_ERROR: &str = "3: Windows could not enumerate all radios. Check Windows Settings.";
const READ_ERROR: &str = "3: The wireless device is unavailable. Refresh before reviewing.";
const ACCESS_ERROR: &str = "3: Could not obtain radio access. Check Windows Settings.";
const WRITE_ERROR: &str = "5: Could not verify the radio change. Check Windows Settings.";

// The projected WinRT operations return different result types. Never join
// indefinitely. A late callback only owns its channel, never a pending write.
macro_rules! complete {
    ($operation:expr, $deadline:expr, $error:expr) => {{
        let operation = $operation.map_err(|_| $error)?;
        let (send, receive) = mpsc::sync_channel(1);
        operation
            .when(move |result| {
                let _ = send.send(result);
            })
            .map_err(|_| $error)?;
        let result = receive.recv_timeout($deadline.saturating_duration_since(Instant::now()));
        if result.is_err() {
            let _ = operation.Cancel();
        }
        result.map_err(|_| $error)?.map_err(|_| $error)?
    }};
}

fn kind(id: &str) -> Result<RadioKind, String> {
    match id {
        "radio.wifi" => Ok(RadioKind::WiFi),
        "radio.bluetooth" => Ok(RadioKind::Bluetooth),
        _ => Err("2: Unknown wireless setting.".into()),
    }
}

fn enabled(state: RadioState) -> Result<bool, String> {
    match state {
        RadioState::On => Ok(true),
        RadioState::Off => Ok(false),
        RadioState::Disabled => Err("3: Radio disabled by hardware or system policy.".into()),
        _ => Err(READ_ERROR.into()),
    }
}

fn unique<T>(mut matches: impl Iterator<Item = T>) -> Result<T, String> {
    let first = matches
        .next()
        .ok_or("3: No matching wireless device found.")?;
    if matches.next().is_some() {
        return Err("3: Multiple matching radios. Choose a device in Windows Settings.".into());
    }
    Ok(first)
}

fn resolve(id: &str) -> Result<(String, Radio), String> {
    let wanted = kind(id)?;
    let deadline = Instant::now() + Duration::from_millis(1500);
    let query = Radio::GetDeviceSelector().map_err(|_| ENUM_ERROR)?;
    if query.is_empty() {
        return Err(ENUM_ERROR.into());
    }
    let devices = complete!(
        DeviceInformation::FindAllAsyncAqsFilter(&query),
        deadline,
        ENUM_ERROR
    );
    let mut matches = Vec::new();
    for i in 0..devices.Size().map_err(|_| ENUM_ERROR)? {
        if Instant::now() >= deadline {
            return Err(ENUM_ERROR.into());
        }
        let device = devices
            .GetAt(i)
            .and_then(|d| d.Id())
            .map_err(|_| ENUM_ERROR)?;
        if device.is_empty() {
            return Err(ENUM_ERROR.into());
        }
        // Never skip an unclassified radio: it could be another match.
        let radio = complete!(Radio::FromIdAsync(&device), deadline, ENUM_ERROR);
        if radio.Kind().map_err(|_| ENUM_ERROR)? == wanted {
            let owner = String::from_utf16(&device).map_err(|_| ENUM_ERROR)?;
            matches.push((owner, radio));
        }
    }
    unique(matches.into_iter())
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    let (owner, radio) = resolve(id)?;
    let value = enabled(radio.State().map_err(|_| READ_ERROR)?)?;
    Ok(Reading::of(owner, Value::Bool(value)))
}

// One worker handles the interactive session. Cache only granted permission,
// never a hardware snapshot. SetStateAsync still checks the current policy.
thread_local! {
    static GRANTED: Cell<bool> = const { Cell::new(false) };
}

fn check_access(status: RadioAccessStatus) -> Result<(), String> {
    match status {
        RadioAccessStatus::Allowed => Ok(()),
        RadioAccessStatus::DeniedByUser => Err("3: Radio control permission was declined.".into()),
        RadioAccessStatus::DeniedBySystem => Err("3: Windows policy blocks radio control.".into()),
        _ => Err(ACCESS_ERROR.into()),
    }
}

fn require_access() -> Result<(), String> {
    if !GRANTED.get() {
        let deadline = Instant::now() + Duration::from_secs(60);
        let status = complete!(Radio::RequestAccessAsync(), deadline, ACCESS_ERROR);
        check_access(status)?;
        GRANTED.set(true);
    }
    Ok(())
}

fn verify_review(owner: &str, scope: &str, current: bool, requested: bool) -> Result<(), String> {
    // A real switch change always starts in the opposite position. If the
    // requested state is already active, someone else may have changed it.
    if scope.is_empty() || owner != scope || current == requested {
        return Err("3: Radio or state changed. Refresh and review the change again.".into());
    }
    Ok(())
}

pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    let requested = crate::switch(value)?;
    kind(id)?;
    if scope.is_empty() {
        return Err("3: Missing reviewed radio identity.".into());
    }
    require_access()?;
    // The consent prompt may have stayed open through a device replacement.
    // Re-enumerate afterwards and write only to the same still-matching object.
    let (owner, radio) = resolve(id)?;
    let current = enabled(radio.State().map_err(|_| READ_ERROR)?)?;
    verify_review(&owner, scope, current, requested)?;
    let target = if requested {
        RadioState::On
    } else {
        RadioState::Off
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = complete!(radio.SetStateAsync(target), deadline, WRITE_ERROR);
    check_access(status).inspect_err(|_| GRANTED.set(false))?;
    // Allowed only means Windows queued the transition. Observe this specific
    // device without issuing a second write. The engine rechecks the owner.
    loop {
        if radio.State().map_err(|_| WRITE_ERROR)? == target {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(WRITE_ERROR.into());
        }
        thread::sleep(Duration::from_millis(50));
    }
}

pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("3: Radio changes require a reviewed device identity.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_changes_require_a_single_unchanged_device_and_state() {
        assert!(unique(std::iter::empty::<u8>()).is_err());
        assert!(unique([1, 2].into_iter()).is_err());
        assert_eq!(unique([1].into_iter()), Ok(1));
        assert!(verify_review("a", "a", true, false).is_ok());
        assert!(verify_review("a", "a", false, true).is_ok());
        assert!(verify_review("a", "b", true, false).is_err());
        assert!(verify_review("a", "a", true, true).is_err());
        assert!(verify_review("", "", false, true).is_err());
        assert!(write("radio.wifi", &Value::Bool(true)).is_err());
        assert!(write_checked("radio.wifi", &Value::Bool(true), "").is_err());
    }

    #[test]
    fn radio_reads_and_permissions_never_assume_success() {
        assert_eq!(enabled(RadioState::On), Ok(true));
        assert_eq!(enabled(RadioState::Off), Ok(false));
        assert!(enabled(RadioState::Unknown).is_err());
        assert!(enabled(RadioState::Disabled).is_err());
        assert!(check_access(RadioAccessStatus::Allowed).is_ok());
        for refusal in [
            RadioAccessStatus::Unspecified,
            RadioAccessStatus::DeniedByUser,
            RadioAccessStatus::DeniedBySystem,
        ] {
            assert!(check_access(refusal).is_err());
        }
        assert_eq!(kind("radio.wifi"), Ok(RadioKind::WiFi));
        assert_eq!(kind("radio.bluetooth"), Ok(RadioKind::Bluetooth));
        assert!(kind("radio.mobile").is_err());
    }
}
