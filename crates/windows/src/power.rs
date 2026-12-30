//! Read and update the active Windows 11 power plan. Battery settings are DC values.
//! A plan can contain settings ignored by the current hardware (e.g. a lid, light
//! sensor or PCIe state). Verification covers the stored policy, not hardware behavior.
//! https://learn.microsoft.com/windows/win32/api/powersetting/
//! https://learn.microsoft.com/windows-hardware/customize/power-settings/
use crate::Reading;
use domain::settings::Kind;
use serde_json::{Value, json};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree, WIN32_ERROR},
        System::{
            Power::{
                ACCESS_AC_POWER_SETTING_INDEX, ACCESS_DC_POWER_SETTING_INDEX, PowerGetActiveScheme,
                PowerReadACValueIndex, PowerReadDCValueIndex, PowerReadPossibleValue,
                PowerSetActiveScheme, PowerSettingAccessCheck, PowerWriteACValueIndex,
                PowerWriteDCValueIndex,
            },
            SystemServices::{
                GUID_ALLOW_RTC_WAKE, GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS,
                GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS, GUID_DISK_POWERDOWN_TIMEOUT,
                GUID_DISK_SUBGROUP, GUID_ENERGY_SAVER_BATTERY_THRESHOLD,
                GUID_ENERGY_SAVER_BRIGHTNESS, GUID_ENERGY_SAVER_SUBGROUP, GUID_HIBERNATE_TIMEOUT,
                GUID_LIDCLOSE_ACTION, GUID_PCIEXPRESS_ASPM_POLICY,
                GUID_PCIEXPRESS_SETTINGS_SUBGROUP, GUID_POWERBUTTON_ACTION,
                GUID_PROCESSOR_PERF_BOOST_MODE, GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE,
                GUID_PROCESSOR_SETTINGS_SUBGROUP, GUID_PROCESSOR_THROTTLE_MAXIMUM,
                GUID_PROCESSOR_THROTTLE_MINIMUM, GUID_SLEEP_SUBGROUP, GUID_SLEEPBUTTON_ACTION,
                GUID_STANDBY_TIMEOUT, GUID_SYSTEM_BUTTON_SUBGROUP,
                GUID_VIDEO_ADAPTIVE_DISPLAY_BRIGHTNESS, GUID_VIDEO_ADAPTIVE_POWERDOWN,
                GUID_VIDEO_CONSOLE_LOCK_TIMEOUT, GUID_VIDEO_DIM_TIMEOUT,
                GUID_VIDEO_POWERDOWN_TIMEOUT, GUID_VIDEO_SUBGROUP,
            },
        },
    },
    core::GUID,
};

struct Policy {
    group: GUID,
    setting: GUID,
    battery: bool,
    kind: Kind,
}

fn policy(id: &str) -> Result<Policy, String> {
    let unknown = || "3: Unknown power setting".to_string();
    let spec = domain::settings::find(id).ok_or_else(unknown)?;
    let (key, battery) = if let Some(key) = id.strip_suffix("Battery") {
        (key, true)
    } else {
        (id.strip_suffix("Plugged").ok_or_else(unknown)?, false)
    };
    let (group, setting) = match key {
        "power.screenOff" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_POWERDOWN_TIMEOUT),
        "power.brightness" => (
            GUID_VIDEO_SUBGROUP,
            GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS,
        ),
        "power.sleep" => (GUID_SLEEP_SUBGROUP, GUID_STANDBY_TIMEOUT),
        "power.lockDisplay" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_CONSOLE_LOCK_TIMEOUT),
        "power.dimAfter" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_DIM_TIMEOUT),
        "power.dimBrightness" => (
            GUID_VIDEO_SUBGROUP,
            GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS,
        ),
        "power.adaptiveDisplay" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_ADAPTIVE_POWERDOWN),
        "power.adaptiveBrightness" => (GUID_VIDEO_SUBGROUP, GUID_VIDEO_ADAPTIVE_DISPLAY_BRIGHTNESS),
        "power.diskIdle" => (GUID_DISK_SUBGROUP, GUID_DISK_POWERDOWN_TIMEOUT),
        "power.hibernateAfter" => (GUID_SLEEP_SUBGROUP, GUID_HIBERNATE_TIMEOUT),
        "power.wakeTimers" => (GUID_SLEEP_SUBGROUP, GUID_ALLOW_RTC_WAKE),
        "power.pcieSavings" => (
            GUID_PCIEXPRESS_SETTINGS_SUBGROUP,
            GUID_PCIEXPRESS_ASPM_POLICY,
        ),
        "power.cpuMin" => (
            GUID_PROCESSOR_SETTINGS_SUBGROUP,
            GUID_PROCESSOR_THROTTLE_MINIMUM,
        ),
        "power.cpuMax" => (
            GUID_PROCESSOR_SETTINGS_SUBGROUP,
            GUID_PROCESSOR_THROTTLE_MAXIMUM,
        ),
        "power.cpuEnergy" => (
            GUID_PROCESSOR_SETTINGS_SUBGROUP,
            GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE,
        ),
        "power.cpuBoost" => (
            GUID_PROCESSOR_SETTINGS_SUBGROUP,
            GUID_PROCESSOR_PERF_BOOST_MODE,
        ),
        "power.lidClose" => (GUID_SYSTEM_BUTTON_SUBGROUP, GUID_LIDCLOSE_ACTION),
        "power.powerButton" => (GUID_SYSTEM_BUTTON_SUBGROUP, GUID_POWERBUTTON_ACTION),
        "power.sleepButton" => (GUID_SYSTEM_BUTTON_SUBGROUP, GUID_SLEEPBUTTON_ACTION),
        "power.saverBrightness" => (GUID_ENERGY_SAVER_SUBGROUP, GUID_ENERGY_SAVER_BRIGHTNESS),
        "power.saverThreshold" => (
            GUID_ENERGY_SAVER_SUBGROUP,
            GUID_ENERGY_SAVER_BATTERY_THRESHOLD,
        ),
        _ => return Err(unknown()),
    };
    Ok(Policy {
        group,
        setting,
        battery,
        kind: spec.kind,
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

impl Policy {
    fn read_index(&self, plan: &GUID) -> Result<u32, String> {
        let mut index = 0;
        // SAFETY: all GUIDs and the DWORD outlive these synchronous calls.
        let result = unsafe {
            if self.battery {
                WIN32_ERROR(PowerReadDCValueIndex(
                    None,
                    Some(plan),
                    Some(&self.group),
                    Some(&self.setting),
                    &mut index,
                ))
            } else {
                PowerReadACValueIndex(
                    None,
                    Some(plan),
                    Some(&self.group),
                    Some(&self.setting),
                    &mut index,
                )
            }
        };
        result
            .ok()
            .map_err(|e| super::error("PowerReadValueIndex", e))?;
        Ok(index)
    }

    fn decode(&self, id: &str, index: u32) -> Result<Value, String> {
        let value = match self.kind {
            Kind::Switch if index <= 1 => json!(index == 1),
            Kind::Switch => return Err(super::custom()),
            _ => json!(index),
        };
        domain::validate(id, &value).map_err(|_| super::custom())?;
        Ok(value)
    }

    fn encode(&self, id: &str, value: &Value) -> Result<u32, String> {
        domain::validate_write(id, value)?;
        match self.kind {
            Kind::Switch => Ok(u32::from(super::switch(value)?)),
            _ => super::word(value),
        }
    }

    fn check_access(&self, index: u32) -> Result<(), String> {
        let access = if self.battery {
            ACCESS_DC_POWER_SETTING_INDEX
        } else {
            ACCESS_AC_POWER_SETTING_INDEX
        };
        // SAFETY: the Power API borrows both GUIDs only for these synchronous calls.
        // Querying an index with a null buffer tests availability without retrieving
        // or misinterpreting the underlying data as a setting index.
        unsafe {
            PowerSettingAccessCheck(access, Some(&self.setting))
                .ok()
                .map_err(|e| super::error("Power setting blocked by Windows policy", e))?;
            if matches!(self.kind, Kind::Choice(_)) {
                let mut size = 0;
                PowerReadPossibleValue(
                    None,
                    Some(&self.group),
                    Some(&self.setting),
                    None,
                    index,
                    None,
                    &mut size,
                )
                .ok()
                .map_err(|e| super::error("Power option unavailable on this system", e))?;
            }
        }
        Ok(())
    }

    fn store(&self, plan: &GUID, index: u32) -> Result<(), String> {
        // SAFETY: all GUIDs outlive these synchronous calls. Never write to the
        // default plan by passing null, even if the current plan has changed.
        let result = unsafe {
            if self.battery {
                WIN32_ERROR(PowerWriteDCValueIndex(
                    None,
                    plan,
                    Some(&self.group),
                    Some(&self.setting),
                    index,
                ))
            } else {
                PowerWriteACValueIndex(None, plan, Some(&self.group), Some(&self.setting), index)
            }
        };
        result
            .ok()
            .map_err(|e| super::write_error("PowerWriteValueIndex", e))?;
        // Never knowingly reactivate an old plan after Windows moved to a different
        // one. Failure after storage is uncertain, not a clean rejection.
        if active_plan().as_ref() != Ok(plan) {
            return Err("5: Saved, but the active power plan changed or became unavailable. Check both plans.".into());
        }
        // SAFETY: PowerSetActiveScheme borrows this exact plan for the call.
        unsafe { PowerSetActiveScheme(None, Some(plan)) }
            .ok()
            .map_err(|e| {
                format!(
                    "5: Saved, but could not activate the power setting (0x{:08X})",
                    e.code().0 as u32
                )
            })
    }
}

/// The raw reading names the power plan, so switching plans blocks an undo.
pub(super) fn read(id: &str) -> Result<Reading, String> {
    let p = policy(id)?;
    let plan = active_plan()?;
    let value = p.decode(id, p.read_index(&plan)?)?;
    if active_plan()? != plan {
        return Err("3: Power plan changed during the read. Refresh to retry.".into());
    }
    Ok(Reading::of(format!("{plan:?}"), value))
}

fn ensure_plan(plan: &GUID, scope: &str) -> Result<(), String> {
    if format!("{plan:?}") != scope {
        return Err("4: The active power plan changed. Review the current plan first.".into());
    }
    Ok(())
}

pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    let p = policy(id)?;
    let index = p.encode(id, value)?;
    let plan = active_plan()?;
    ensure_plan(&plan, scope)?;
    // Also check the previous index is restorable before replacing it.
    let before = p.read_index(&plan)?;
    p.decode(id, before)?;
    if before == index {
        return Ok(());
    }
    p.check_access(index)?;
    if matches!(p.kind, Kind::Choice(_)) {
        p.check_access(before)?;
    }
    ensure_plan(&active_plan()?, scope)?;
    p.store(&plan, index)
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let plan = active_plan()?;
    write_checked(id, value, &format!("{plan:?}"))
}

/// Never try one-second timeouts, an extreme CPU cap, a shutdown button action
/// or PCIe link transitions on an unattended runner.
#[cfg(test)]
pub(super) fn test_alternatives(id: &str, before: &Value) -> Vec<Value> {
    let Ok(p) = policy(id) else { return vec![] };
    let samples: &[u32] = match p.setting {
        GUID_VIDEO_POWERDOWN_TIMEOUT
        | GUID_VIDEO_CONSOLE_LOCK_TIMEOUT
        | GUID_VIDEO_DIM_TIMEOUT
        | GUID_DISK_POWERDOWN_TIMEOUT
        | GUID_STANDBY_TIMEOUT
        | GUID_HIBERNATE_TIMEOUT => &[1800, 3600],
        GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS | GUID_ENERGY_SAVER_BRIGHTNESS => &[75, 80],
        GUID_ENERGY_SAVER_BATTERY_THRESHOLD => &[15, 20],
        GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE => &[40, 50],
        GUID_ALLOW_RTC_WAKE => &[1, 2],
        GUID_VIDEO_ADAPTIVE_POWERDOWN => &[0, 1],
        _ => &[],
    };
    samples
        .iter()
        .filter_map(|&n| p.decode(id, n).ok())
        .filter(|v| v != before)
        .take(1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "read-only check of the active Windows power scheme"]
    fn live_power_indexes() {
        let mut readable = 0;
        let mut allowed = 0;
        for entry in domain::settings::all().filter(|spec| spec.id.starts_with("power.")) {
            let id = entry.id;
            let Ok(reading) = read(id) else {
                println!("{id}: unavailable");
                continue;
            };
            readable += 1;
            assert!(reading.scope.is_some());
            let p = policy(id).unwrap();
            let index = p.encode(id, &reading.value).unwrap();
            match p.check_access(index) {
                Ok(()) => allowed += 1,
                Err(error) => println!("{id}: {error}"),
            }
        }
        println!("{readable} readable policies, {allowed} passed access and option checks.");
        assert!(readable > 0, "No readable power settings");
    }

    #[test]
    fn every_power_entry_has_a_distinct_index_and_roundtrips() {
        let mut seen = Vec::new();
        for entry in domain::settings::all().filter(|spec| spec.id.starts_with("power.")) {
            let id = entry.id;
            let p = policy(id).unwrap();
            let key = (p.group, p.setting, p.battery);
            assert!(entry.scoped && !seen.contains(&key), "{id}");
            seen.push(key);
            let max = domain::numeric_bounds(id).map_or(1, |(_, max)| max);
            for index in [0, 1, max] {
                let decoded = p.decode(id, index).unwrap();
                assert_eq!(p.encode(id, &decoded), Ok(index));
                for alternative in test_alternatives(id, &decoded) {
                    assert_ne!(alternative, decoded);
                    p.encode(id, &alternative).unwrap();
                }
            }
            assert!(p.decode(id, max + 1).is_err());
            assert!(p.encode(id, &json!(-1)).is_err());
            assert!(p.encode(id, &json!(1.5)).is_err());
        }
        assert_eq!(seen.len(), 41);
        assert!(policy("power.other").is_err());
        assert!(policy("power.saverThresholdPlugged").is_err());
    }

    #[test]
    fn stale_or_unreadable_plan_cannot_be_substituted() {
        let plan = GUID::from_u128(123);
        assert!(ensure_plan(&plan, &format!("{plan:?}")).is_ok());
        assert!(ensure_plan(&GUID::from_u128(456), &format!("{plan:?}")).is_err());
        assert!(ensure_plan(&plan, "").is_err());
    }

    #[test]
    fn choices_use_zero_based_indexes_not_native_power_action_values() {
        let button = policy("power.powerButtonPlugged").unwrap();
        assert_eq!(button.setting, GUID_POWERBUTTON_ACTION);
        assert!(!button.battery);
        assert_eq!(button.encode("power.powerButtonPlugged", &json!(3)), Ok(3));
        let lid = policy("power.lidCloseBattery").unwrap();
        assert!(lid.battery);
        assert!(lid.decode("power.lidCloseBattery", 4).is_err());
        assert!(test_alternatives("power.lidCloseBattery", &json!(1)).is_empty());
    }
}
