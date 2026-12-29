//! Screen and sleep timeouts of the active power plan, in seconds. Zero means never.
//! See https://learn.microsoft.com/windows/win32/api/powersetting/
use serde_json::{Value, json};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        System::{
            Power::{
                PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex,
                PowerSetActiveScheme, PowerWriteACValueIndex, PowerWriteDCValueIndex,
            },
            SystemServices::{
                GUID_SLEEP_SUBGROUP, GUID_STANDBY_TIMEOUT, GUID_VIDEO_POWERDOWN_TIMEOUT,
                GUID_VIDEO_SUBGROUP,
            },
        },
    },
    core::GUID,
};

struct Timeout {
    group: GUID,
    setting: GUID,
    battery: bool,
}

fn timeout(id: &str) -> Result<Timeout, String> {
    let (group, setting, battery) = match id {
        "power.screenOffPlugged" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_POWERDOWN_TIMEOUT, false),
        "power.screenOffBattery" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_POWERDOWN_TIMEOUT, true),
        "power.sleepPlugged" => (GUID_SLEEP_SUBGROUP, GUID_STANDBY_TIMEOUT, false),
        "power.sleepBattery" => (GUID_SLEEP_SUBGROUP, GUID_STANDBY_TIMEOUT, true),
        _ => return Err("3: Unknown power timeout".into()),
    };
    Ok(Timeout {
        group,
        setting,
        battery,
    })
}

fn active_plan() -> Result<GUID, String> {
    let mut plan: *mut GUID = std::ptr::null_mut();
    // SAFETY: on success Windows stores a GUID allocated with LocalAlloc. It is copied
    // before being released exactly once.
    unsafe {
        PowerGetActiveScheme(None, &mut plan)
            .ok()
            .map_err(|e| super::error("PowerGetActiveScheme", e))?;
        if plan.is_null() {
            return Err("3: No active power plan".into());
        }
        let copy = *plan;
        LocalFree(Some(HLOCAL(plan.cast())));
        Ok(copy)
    }
}

/// Returns the timeout and a raw value that also identifies the power plan.
pub(super) fn read(id: &str) -> Result<(Value, Value), String> {
    let t = timeout(id)?;
    let plan = active_plan()?;
    let mut seconds = 0;
    // SAFETY: all GUIDs and the DWORD outlive these synchronous calls.
    let result = unsafe {
        if t.battery {
            windows::Win32::Foundation::WIN32_ERROR(PowerReadDCValueIndex(
                None,
                Some(&plan),
                Some(&t.group),
                Some(&t.setting),
                &mut seconds,
            ))
        } else {
            PowerReadACValueIndex(
                None,
                Some(&plan),
                Some(&t.group),
                Some(&t.setting),
                &mut seconds,
            )
        }
    };
    result
        .ok()
        .map_err(|e| super::error("PowerReadValueIndex", e))?;
    Ok((
        json!(seconds),
        json!({"plan":format!("{plan:?}"),"seconds":seconds}),
    ))
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let t = timeout(id)?;
    let seconds = value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("2: Expected seconds")?;
    let plan = active_plan()?;
    // SAFETY: all GUIDs outlive these synchronous calls.
    let result = unsafe {
        if t.battery {
            windows::Win32::Foundation::WIN32_ERROR(PowerWriteDCValueIndex(
                None,
                &plan,
                Some(&t.group),
                Some(&t.setting),
                seconds,
            ))
        } else {
            PowerWriteACValueIndex(None, &plan, Some(&t.group), Some(&t.setting), seconds)
        }
    };
    result
        .ok()
        .map_err(|e| super::write_error("PowerWriteValueIndex", e))?;
    // The stored value takes effect once its plan is activated again.
    // SAFETY: the GUID outlives this synchronous call.
    unsafe { PowerSetActiveScheme(None, Some(&plan)) }
        .ok()
        .map_err(|e| {
            format!(
                "5: Saved, but could not activate the timeout (0x{:08X})",
                e.code().0 as u32
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_power_entry_has_a_distinct_timeout() {
        let mut seen = Vec::new();
        for entry in catalog::entries().iter().filter(|e| domain::is_power(e.id)) {
            let t = timeout(entry.id).unwrap();
            let key = (t.group, t.setting, t.battery);
            assert!(!seen.contains(&key), "{}", entry.id);
            seen.push(key);
            assert!(write(entry.id, &json!(-1)).is_err());
            assert!(write(entry.id, &json!(true)).is_err());
        }
        assert_eq!(seen.len(), 4);
        assert!(timeout("power.other").is_err());
    }

    /// Changes the active power plan, then puts every timeout back. Requires a disposable
    /// account or VM and an explicit opt-in, so including ignored tests is still safe.
    #[test]
    #[ignore = "writes power timeouts on a disposable Windows account"]
    fn live_power_write_and_restore() {
        if std::env::var("RUSTDECK_DISPOSABLE_ACCOUNT").as_deref() != Ok("yes") {
            println!("Skipped. Set RUSTDECK_DISPOSABLE_ACCOUNT=yes on a disposable account.");
            return;
        }
        for id in [
            "power.screenOffPlugged",
            "power.screenOffBattery",
            "power.sleepPlugged",
            "power.sleepBattery",
        ] {
            let (before, raw) = read(id).unwrap();
            let other = if before == json!(1260) {
                json!(1320)
            } else {
                json!(1260)
            };
            let changed = write(id, &other).and_then(|()| read(id));
            let restored = write(id, &before).and_then(|()| read(id));
            assert_eq!(restored, Ok((before.clone(), raw.clone())), "{id}");
            let (value, plan) = changed.unwrap();
            assert_eq!(value, other, "{id}");
            assert_eq!(plan["plan"], raw["plan"], "{id}");
            println!("{id}: {before} -> {other} -> {before}");
        }
    }
}
