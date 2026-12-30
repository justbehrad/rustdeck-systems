//! Precision touchpad user settings. Windows SDK WinUser.h TOUCHPAD_PARAMETERS_V1.
//! https://learn.microsoft.com/windows-hardware/design/component-guidelines/touchpad-tuning-guidelines
use crate::{Reading, switch, word};
use serde_json::{Value, json};
use windows::Win32::UI::WindowsAndMessaging::*;

// Stable version 1. Both bitfield groups occupy one 32-bit word on Windows.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Parameters {
    version: u32,
    contacts: u32,
    legacy: u32,
    status: u32,
    flags: u32,
    sensitivity: u32,
    speed: u32,
    intensity: u32,
    force: u32,
    zone_width: u32,
    zone_height: u32,
}
const _: () = assert!(size_of::<Parameters>() == 44);
const GET: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0xae);
const SET: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0xaf);
fn flag(id: &str) -> Result<u32, String> {
    let shift = match id {
        "touchpad.keepActive" => 0,
        "touchpad.feedback" => 1,
        "touchpad.tap" => 2,
        "touchpad.tapDrag" => 3,
        "touchpad.twoTap" => 4,
        "touchpad.rightZone" => 5,
        "touchpad.acceleration" => 6,
        "touchpad.scroll" => 7,
        "touchpad.zoom" => 8,
        "touchpad.reverse" => 9,
        _ => return Err("2: Unknown touchpad setting.".into()),
    };
    Ok(1 << shift)
}
impl Parameters {
    fn fetch(id: &str) -> Result<Self, String> {
        let mut p = Self {
            version: 1,
            ..Default::default()
        };
        // SAFETY: this live, writable V1 structure includes both reserved bitfields.
        unsafe {
            SystemParametersInfoW(
                GET,
                size_of::<Self>() as u32,
                Some((&raw mut p).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .map_err(|_| "3: Precision touchpad settings require Windows build 26027 or later.")?;
        p.available(id)?;
        Ok(p)
    }
    fn available(&self, id: &str) -> Result<(), String> {
        if self.version != 1 || self.status & 1 == 0 {
            return Err("3: No precision touchpad detected.".into());
        }
        if matches!(id, "touchpad.feedback" | "touchpad.feedbackStrength")
            && self.status & (1 << 5) == 0
        {
            return Err("3: Touchpad haptics unavailable.".into());
        }
        if id == "touchpad.clickForce" && self.status & (1 << 6) == 0 {
            return Err("3: This touchpad has no adjustable click force.".into());
        }
        Ok(())
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        Ok(match id {
            "touchpad.sensitivity" => json!(self.sensitivity),
            "touchpad.speed" => json!(self.speed),
            "touchpad.feedbackStrength" => json!(self.intensity),
            "touchpad.clickForce" => json!(self.force),
            "touchpad.zoneWidth" => json!(self.zone_width),
            "touchpad.zoneHeight" => json!(self.zone_height),
            _ => json!(self.flags & flag(id)? != 0),
        })
    }
    fn set(&mut self, id: &str, value: &Value) -> Result<(), String> {
        domain::validate(id, value)?;
        match id {
            "touchpad.sensitivity" => self.sensitivity = word(value)?,
            "touchpad.speed" => self.speed = word(value)?,
            "touchpad.feedbackStrength" => self.intensity = word(value)?,
            "touchpad.clickForce" => self.force = word(value)?,
            "touchpad.zoneWidth" => self.zone_width = word(value)?,
            "touchpad.zoneHeight" => self.zone_height = word(value)?,
            _ => {
                let mask = flag(id)?;
                if switch(value)? {
                    self.flags |= mask
                } else {
                    self.flags &= !mask
                }
            }
        }
        Ok(())
    }
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    let value = Parameters::fetch(id)?.get(id)?;
    domain::validate(id, &value).map_err(|_| crate::custom())?;
    Ok(Reading::from(value))
}
pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let mut p = Parameters::fetch(id)?;
    p.set(id, value)?;
    // SAFETY: pass the same size and version we read, with only one field modified.
    unsafe {
        SystemParametersInfoW(
            SET,
            size_of::<Parameters>() as u32,
            Some((&raw mut p).cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| crate::write_error("SPI_SETTOUCHPADPARAMETERS", e))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn touchpad_round_trip_preserves_unrelated_fields() {
        let baseline = Parameters {
            version: 1,
            status: 1,
            flags: 0xa5a5a5a5,
            sensitivity: 2,
            speed: 5,
            intensity: 30,
            ..Default::default()
        };
        assert!(baseline.available("touchpad.feedback").is_err());
        assert!(baseline.available("touchpad.feedbackStrength").is_err());
        assert!(baseline.available("touchpad.clickForce").is_err());
        assert!(baseline.available("touchpad.zoneWidth").is_ok());
        let haptic = Parameters {
            status: 1 | 1 << 5 | 1 << 6,
            ..baseline
        };
        assert!(haptic.available("touchpad.feedbackStrength").is_ok());
        assert!(haptic.available("touchpad.clickForce").is_ok());
        assert!(Parameters::default().available("touchpad.tap").is_err());
        let mut masks = 0;
        for spec in domain::settings::all().filter(|s| s.id.starts_with("touchpad.")) {
            let mut p = baseline;
            let id = spec.id;
            let old = p.get(id).unwrap();
            let new = match old.as_bool() {
                Some(b) => json!(!b),
                None => json!(1),
            };
            p.set(id, &new).unwrap();
            assert_eq!(p.get(id).unwrap(), new);
            if old.is_boolean() {
                let mask = p.flags ^ baseline.flags;
                assert_eq!(mask.count_ones(), 1);
                assert_eq!(masks & mask, 0);
                masks |= mask;
            }
            p.set(id, &old).unwrap();
            assert_eq!(p, baseline);
        }
        assert_eq!(masks, 0x3ff);
    }
}
