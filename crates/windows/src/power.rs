//! Read and update the active Windows 11 power plan. Battery settings are DC values.
//! A plan can contain settings ignored by the current hardware (e.g. a lid, light
//! sensor or PCIe state). Verification covers the stored policy, not hardware behavior.
//! https://learn.microsoft.com/windows/win32/api/powersetting/
//! https://learn.microsoft.com/windows-hardware/customize/power-settings/
//!
//! The power mode and the choice of a plan are not part of a plan. They name a constant
//! owner, so a reviewed change or an undo of them does not depend on the active plan.
//! https://learn.microsoft.com/windows/win32/api/powrprof/nf-powrprof-powersetuserconfiguredacpowermode
//! https://learn.microsoft.com/windows/win32/power/power-policy-settings
use crate::Reading;
use domain::settings::Kind;
use serde_json::{Value, json};
use std::{ffi::c_void, sync::LazyLock};
use windows::{
    Win32::{
        Foundation::{E_ACCESSDENIED, ERROR_NO_MORE_ITEMS, HLOCAL, LocalFree, WIN32_ERROR},
        System::{
            Power::{
                ACCESS_AC_POWER_SETTING_INDEX, ACCESS_ACTIVE_SCHEME, ACCESS_DC_POWER_SETTING_INDEX,
                ACCESS_SCHEME, GetSystemPowerStatus, PowerEnumerate, PowerGetActiveScheme,
                PowerReadACValueIndex, PowerReadDCValueIndex, PowerReadPossibleValue,
                PowerSetActiveScheme, PowerSettingAccessCheck, PowerWriteACValueIndex,
                PowerWriteDCValueIndex, SYSTEM_POWER_STATUS,
            },
            SystemServices::{
                GUID_ALLOW_AWAYMODE, GUID_ALLOW_RTC_WAKE, GUID_BATTERY_DISCHARGE_ACTION_0,
                GUID_BATTERY_DISCHARGE_ACTION_1, GUID_BATTERY_DISCHARGE_FLAGS_1,
                GUID_BATTERY_DISCHARGE_LEVEL_0, GUID_BATTERY_DISCHARGE_LEVEL_1,
                GUID_BATTERY_SUBGROUP, GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS,
                GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS, GUID_DISK_POWERDOWN_TIMEOUT,
                GUID_DISK_SUBGROUP, GUID_ENERGY_SAVER_BATTERY_THRESHOLD,
                GUID_ENERGY_SAVER_BRIGHTNESS, GUID_ENERGY_SAVER_SUBGROUP,
                GUID_HIBERNATE_FASTS4_POLICY, GUID_HIBERNATE_TIMEOUT, GUID_LIDCLOSE_ACTION,
                GUID_MAX_POWER_SAVINGS, GUID_MIN_POWER_SAVINGS, GUID_PCIEXPRESS_ASPM_POLICY,
                GUID_PCIEXPRESS_SETTINGS_SUBGROUP, GUID_POWERBUTTON_ACTION,
                GUID_PROCESSOR_PERF_BOOST_MODE, GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE,
                GUID_PROCESSOR_SETTINGS_SUBGROUP, GUID_PROCESSOR_THROTTLE_MAXIMUM,
                GUID_PROCESSOR_THROTTLE_MINIMUM, GUID_SLEEP_SUBGROUP, GUID_SLEEPBUTTON_ACTION,
                GUID_STANDBY_TIMEOUT, GUID_SYSTEM_BUTTON_SUBGROUP, GUID_SYSTEM_COOLING_POLICY,
                GUID_TYPICAL_POWER_SAVINGS, GUID_UNATTEND_SLEEP_TIMEOUT,
                GUID_VIDEO_ADAPTIVE_DISPLAY_BRIGHTNESS, GUID_VIDEO_ADAPTIVE_POWERDOWN,
                GUID_VIDEO_CONSOLE_LOCK_TIMEOUT, GUID_VIDEO_DIM_TIMEOUT,
                GUID_VIDEO_POWERDOWN_TIMEOUT, GUID_VIDEO_SUBGROUP,
            },
        },
    },
    core::{Error, GUID, PCSTR, PCWSTR, s, w},
};

#[derive(Clone, Copy)]
struct Policy {
    group: GUID,
    setting: GUID,
    battery: bool,
    kind: Kind,
    /// Windows index of the first choice. An earlier index is a custom value.
    first: u32,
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
        "power.hybridSleep" => (GUID_SLEEP_SUBGROUP, GUID_HIBERNATE_FASTS4_POLICY),
        "power.unattendedSleep" => (GUID_SLEEP_SUBGROUP, GUID_UNATTEND_SLEEP_TIMEOUT),
        "power.awayMode" => (GUID_SLEEP_SUBGROUP, GUID_ALLOW_AWAYMODE),
        "power.cooling" => (GUID_PROCESSOR_SETTINGS_SUBGROUP, GUID_SYSTEM_COOLING_POLICY),
        // Alarm 0 is DISCHARGE_POLICY_CRITICAL and alarm 1 is DISCHARGE_POLICY_LOW.
        // https://learn.microsoft.com/windows/win32/power/discharge-policy-constants
        "power.lowLevel" => (GUID_BATTERY_SUBGROUP, GUID_BATTERY_DISCHARGE_LEVEL_1),
        "power.lowAction" => (GUID_BATTERY_SUBGROUP, GUID_BATTERY_DISCHARGE_ACTION_1),
        "power.lowNotice" => (GUID_BATTERY_SUBGROUP, GUID_BATTERY_DISCHARGE_FLAGS_1),
        "power.criticalLevel" => (GUID_BATTERY_SUBGROUP, GUID_BATTERY_DISCHARGE_LEVEL_0),
        "power.criticalAction" => (GUID_BATTERY_SUBGROUP, GUID_BATTERY_DISCHARGE_ACTION_0),
        _ => return Err(unknown()),
    };
    Ok(Policy {
        group,
        setting,
        battery,
        kind: spec.kind,
        first: u32::from(setting == GUID_BATTERY_DISCHARGE_ACTION_0),
    })
}

/// Settings that limit each other. Windows stores any combination, even a critical battery
/// level above the low one, so a contradiction has to be refused here. All are percentages.
struct Range {
    lower: &'static str,
    lower_name: &'static str,
    upper: &'static str,
    upper_name: &'static str,
}

const RANGES: [Range; 2] = [
    Range {
        lower: "power.criticalLevel",
        lower_name: "critical battery level",
        upper: "power.lowLevel",
        upper_name: "low battery level",
    },
    Range {
        lower: "power.cpuMin",
        lower_name: "minimum processor state",
        upper: "power.cpuMax",
        upper_name: "maximum processor state",
    },
];

impl Range {
    /// The range of this setting, its other end and whether it is the lower end itself.
    fn of(id: &str) -> Option<(&'static Self, String, bool)> {
        RANGES.iter().find_map(|range| {
            if let Some(source) = id.strip_prefix(range.lower) {
                return Some((range, format!("{}{source}", range.upper), true));
            }
            let source = id.strip_prefix(range.upper)?;
            Some((range, format!("{}{source}", range.lower), false))
        })
    }

    /// `other` is the present value of the other end.
    fn check(&self, is_lower: bool, before: u32, after: u32, other: u32) -> Result<(), String> {
        let ends = |value| {
            if is_lower {
                (value, other)
            } else {
                (other, value)
            }
        };
        let (name, limit) = (self.lower_name, self.upper_name);
        let (low, high) = ends(before);
        if low > high {
            // Undo could not put this back, so it is treated like any other custom value.
            return Err(format!(
                "3: The {name} ({low}%) is already above the {limit} ({high}%). That cannot be restored here. Correct it in the Windows power options first."
            ));
        }
        let (low, high) = ends(after);
        if low > high {
            let first = if is_lower {
                format!("Raise the {limit}")
            } else {
                format!("Lower the {name}")
            };
            return Err(format!(
                "3: The {name} ({low}%) cannot be above the {limit} ({high}%). {first} first."
            ));
        }
        Ok(())
    }
}

/// The access check reports missing rights and Group Policy alike. Microsoft documents
/// write access for every signed-in user, but Windows Server 2025 reserved it for
/// administrators in our tests.
/// https://learn.microsoft.com/windows/win32/power/administrator-overrides
fn refused(e: Error) -> String {
    let reason = if e.code() == E_ACCESSDENIED {
        "Windows lets only an administrator change this here"
    } else {
        "Power setting blocked by Windows policy"
    };
    super::error(reason, e)
}

/// A clean refusal names the missing rights. Anything else may have changed something.
fn write_error(operation: &str, e: Error) -> String {
    if e.code() == E_ACCESSDENIED {
        return refused(e);
    }
    super::write_error(operation, e)
}

/// The charge in percent while the computer runs on its battery.
fn discharging() -> Option<u32> {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` is a writable structure for this synchronous call.
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    let charge = u32::from(status.BatteryLifePercent);
    (status.ACLineStatus == 0 && charge <= 100).then_some(charge)
}

/// Whether a battery alarm would act on this charge right away. Index 0 does nothing.
fn acts_now(charge: u32, level: u32, action: u32) -> bool {
    action != 0 && charge <= level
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
            _ => json!(index.checked_sub(self.first).ok_or_else(super::custom)?),
        };
        domain::validate(id, &value).map_err(|_| super::custom())?;
        Ok(value)
    }

    fn encode(&self, id: &str, value: &Value) -> Result<u32, String> {
        domain::validate_write(id, value)?;
        match self.kind {
            Kind::Switch => Ok(u32::from(super::switch(value)?)),
            _ => Ok(super::word(value)? + self.first),
        }
    }

    /// Windows acts once the charge is below an alarm. A new level or action must not put
    /// the computer to sleep or shut it down the moment it is saved.
    /// https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-system_power_level
    fn check_charge(&self, plan: &GUID, index: u32) -> Result<(), String> {
        let (level, action) = match self.setting {
            GUID_BATTERY_DISCHARGE_LEVEL_0 | GUID_BATTERY_DISCHARGE_ACTION_0 => (
                GUID_BATTERY_DISCHARGE_LEVEL_0,
                GUID_BATTERY_DISCHARGE_ACTION_0,
            ),
            GUID_BATTERY_DISCHARGE_LEVEL_1 | GUID_BATTERY_DISCHARGE_ACTION_1 => (
                GUID_BATTERY_DISCHARGE_LEVEL_1,
                GUID_BATTERY_DISCHARGE_ACTION_1,
            ),
            _ => return Ok(()),
        };
        let after = |setting| {
            if setting == self.setting {
                Ok(index)
            } else {
                Self { setting, ..*self }.read_index(plan)
            }
        };
        let (level, action) = (after(level)?, after(action)?);
        match discharging() {
            Some(charge) if acts_now(charge, level, action) => Err(format!(
                "3: The battery is at {charge}%, so Windows could act on this at once. Connect the charger first."
            )),
            _ => Ok(()),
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
                .map_err(refused)?;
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
            .map_err(|e| write_error("PowerWriteValueIndex", e))?;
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

/// Settings outside of every plan. Their constant owner keeps an undo possible after the
/// plan changed, while a plan policy stays bound to the plan it was reviewed for.
fn owner(id: &str) -> Option<&'static str> {
    match id {
        "power.modePlugged" | "power.modeBattery" => Some("power mode"),
        "power.plan" => Some("power plan"),
        _ => None,
    }
}

/// The only modes Microsoft documents, in the order of the choice.
const MODES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::from_u128(0),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];
/// The standard plans, in the order of the choice. "Minimum savings" is High performance.
const PLANS: [GUID; 3] = [
    GUID_MAX_POWER_SAVINGS,
    GUID_TYPICAL_POWER_SAVINGS,
    GUID_MIN_POWER_SAVINGS,
];

fn position(known: &[GUID; 3], current: &GUID) -> Result<usize, String> {
    known
        .iter()
        .position(|guid| guid == current)
        .ok_or_else(super::custom)
}

type Export = unsafe extern "system" fn() -> isize;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(name: PCWSTR, reserved: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: PCSTR) -> Option<Export>;
}

/// The system copy of powrprof.dll as an address. It is never unloaded, so its functions
/// stay valid until the process ends.
static POWRPROF: LazyLock<usize> = LazyLock::new(|| {
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    // SAFETY: the name is a NUL-terminated literal, the reserved handle is null as required
    // and the flag limits the search to the system directory.
    unsafe {
        LoadLibraryExW(
            w!("powrprof.dll"),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        ) as usize
    }
});

/// An early Windows 11 build can lack the mode functions. Importing them the usual way
/// would keep the whole app from starting there.
fn export(name: PCSTR) -> Result<Export, String> {
    let module = *POWRPROF as *mut c_void;
    let found = if module.is_null() {
        None
    } else {
        // SAFETY: the module stays loaded and every caller passes a NUL-terminated literal.
        unsafe { GetProcAddress(module, name) }
    };
    found.ok_or_else(|| {
        "3: The power mode needs a newer Windows 11 version. Install the latest updates or use Windows Settings.".into()
    })
}

fn read_mode(id: &str) -> Result<usize, String> {
    type Get = unsafe extern "system" fn(*mut GUID) -> WIN32_ERROR;
    let get = export(if id.ends_with("Battery") {
        s!("PowerGetUserConfiguredDCPowerMode")
    } else {
        s!("PowerGetUserConfiguredACPowerMode")
    })?;
    // All zeros mean "Balanced", so start from a value Windows never reports.
    let mut mode = GUID::from_u128(u128::MAX);
    // SAFETY: `Get` is the documented signature of both functions, and `mode` is a writable
    // GUID for this synchronous call.
    unsafe { std::mem::transmute::<Export, Get>(get)(&mut mode) }
        .ok()
        .map_err(|e| super::error("PowerGetUserConfiguredPowerMode", e))?;
    position(&MODES, &mode)
}

fn write_mode(id: &str, wanted: usize) -> Result<(), String> {
    type Set = unsafe extern "system" fn(*const GUID) -> WIN32_ERROR;
    let set = export(if id.ends_with("Battery") {
        s!("PowerSetUserConfiguredDCPowerMode")
    } else {
        s!("PowerSetUserConfiguredACPowerMode")
    })?;
    // A mode outside the list could not be restored, so reading it already ends here.
    if read_mode(id)? == wanted {
        return Ok(());
    }
    // SAFETY: `Set` is the documented signature of both functions, and the GUID outlives
    // this synchronous call.
    unsafe { std::mem::transmute::<Export, Set>(set)(&MODES[wanted]) }
        .ok()
        .map_err(|e| write_error("PowerSetUserConfiguredPowerMode", e))
}

/// All plans on this computer, including custom ones.
fn installed_plans() -> Result<Vec<GUID>, String> {
    let mut plans = Vec::new();
    // Windows ends the list itself. The bound only rules out an endless one.
    for index in 0..1000 {
        let mut plan = GUID::zeroed();
        let mut size = size_of::<GUID>() as u32;
        // SAFETY: the buffer is one writable GUID and `size` is its exact length.
        let result = unsafe {
            PowerEnumerate(
                None,
                None,
                None,
                ACCESS_SCHEME,
                index,
                Some((&raw mut plan).cast()),
                &mut size,
            )
        };
        if result == ERROR_NO_MORE_ITEMS {
            return Ok(plans);
        }
        result.ok().map_err(|e| super::error("PowerEnumerate", e))?;
        plans.push(plan);
    }
    Err("3: Windows lists too many power plans".into())
}

/// A vendor or custom plan is a custom value. A computer with Modern Standby often has
/// Balanced only, and then there is nothing to choose.
fn read_plan() -> Result<usize, String> {
    let plan = active_plan()?;
    let current = position(&PLANS, &plan)?;
    if !installed_plans()?
        .iter()
        .any(|other| *other != plan && PLANS.contains(other))
    {
        return Err("3: No other standard power plan is installed on this computer.".into());
    }
    Ok(current)
}

fn write_plan(wanted: usize) -> Result<(), String> {
    if read_plan()? == wanted {
        return Ok(());
    }
    let plan = PLANS[wanted];
    if !installed_plans()?.contains(&plan) {
        return Err("3: This power plan is not installed on this computer.".into());
    }
    check_plan_access()?;
    // SAFETY: `plan` outlives this synchronous call.
    unsafe { PowerSetActiveScheme(None, Some(&plan)) }
        .ok()
        .map_err(|e| write_error("PowerSetActiveScheme", e))
}

fn check_plan_access() -> Result<(), String> {
    // SAFETY: asking about the choice of the active plan takes no GUID.
    unsafe { PowerSettingAccessCheck(ACCESS_ACTIVE_SCHEME, None) }
        .ok()
        .map_err(refused)
}

/// The raw reading names the power plan, so switching plans blocks an undo.
pub(super) fn read(id: &str) -> Result<Reading, String> {
    if let Some(owner) = owner(id) {
        let current = if id == "power.plan" {
            read_plan()
        } else {
            read_mode(id)
        }?;
        return Ok(Reading::of(owner, json!(current)));
    }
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
    if let Some(owner) = owner(id) {
        domain::validate_write(id, value)?;
        let wanted = super::word(value)? as usize;
        if scope != owner {
            return Err(format!(
                "4: This reading does not belong to the {owner}. Review it again."
            ));
        }
        return if id == "power.plan" {
            write_plan(wanted)
        } else {
            write_mode(id, wanted)
        };
    }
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
    if let Some((range, other, is_lower)) = Range::of(id) {
        let other = policy(&other)?.read_index(&plan)?;
        range.check(is_lower, before, index, other)?;
    }
    p.check_charge(&plan, index)?;
    p.check_access(index)?;
    if matches!(p.kind, Kind::Choice(_)) {
        p.check_access(before)?;
    }
    ensure_plan(&active_plan()?, scope)?;
    p.store(&plan, index)
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    if let Some(owner) = owner(id) {
        return write_checked(id, value, owner);
    }
    let plan = active_plan()?;
    write_checked(id, value, &format!("{plan:?}"))
}

/// Never try one-second timeouts, an extreme CPU cap or battery level, a shutdown action
/// or PCIe link transitions on an unattended runner.
#[cfg(test)]
pub(super) fn test_alternatives(id: &str, before: &Value) -> Vec<Value> {
    if owner(id).is_some() {
        // Balanced, or the option beside it that saves energy.
        let other = json!(u32::from(*before != json!(1)));
        return vec![other];
    }
    let Ok(p) = policy(id) else { return vec![] };
    let samples: &[u32] = match p.setting {
        GUID_VIDEO_POWERDOWN_TIMEOUT
        | GUID_VIDEO_CONSOLE_LOCK_TIMEOUT
        | GUID_VIDEO_DIM_TIMEOUT
        | GUID_DISK_POWERDOWN_TIMEOUT
        | GUID_STANDBY_TIMEOUT
        | GUID_UNATTEND_SLEEP_TIMEOUT
        | GUID_HIBERNATE_TIMEOUT => &[1800, 3600],
        GUID_BATTERY_DISCHARGE_LEVEL_0 => &[6, 7],
        GUID_BATTERY_DISCHARGE_LEVEL_1 => &[15, 20],
        // Nothing or sleep for a low battery, sleep or hibernation for a critical one.
        GUID_BATTERY_DISCHARGE_ACTION_1 => &[0, 1],
        GUID_BATTERY_DISCHARGE_ACTION_0 => &[1, 2],
        GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS | GUID_ENERGY_SAVER_BRIGHTNESS => &[75, 80],
        GUID_ENERGY_SAVER_BATTERY_THRESHOLD => &[15, 20],
        GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE => &[40, 50],
        GUID_ALLOW_RTC_WAKE => &[1, 2],
        GUID_VIDEO_ADAPTIVE_POWERDOWN
        | GUID_BATTERY_DISCHARGE_FLAGS_1
        | GUID_HIBERNATE_FASTS4_POLICY
        | GUID_ALLOW_AWAYMODE
        | GUID_SYSTEM_COOLING_POLICY => &[0, 1],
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
            let access = if id == "power.plan" {
                check_plan_access()
            } else if owner(id).is_some() {
                println!("{id}: Windows has no access check for the power mode");
                continue;
            } else {
                let p = policy(id).unwrap();
                p.check_access(p.encode(id, &reading.value).unwrap())
            };
            match access {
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
        let mut outside = Vec::new();
        for entry in domain::settings::all().filter(|spec| spec.id.starts_with("power.")) {
            let id = entry.id;
            assert!(entry.scoped, "{id}");
            if owner(id).is_some() {
                assert!(policy(id).is_err(), "{id} is not part of a plan");
                outside.push(id);
                continue;
            }
            let p = policy(id).unwrap();
            let key = (p.group, p.setting, p.battery);
            assert!(!seen.contains(&key), "{id}");
            seen.push(key);
            let (min, max) = domain::numeric_bounds(id).unwrap_or((0, 1));
            let (min, max) = (min + p.first, max + p.first);
            for index in [min, min + 1, max] {
                let decoded = p.decode(id, index).unwrap();
                assert_eq!(p.encode(id, &decoded), Ok(index));
                for alternative in test_alternatives(id, &decoded) {
                    assert_ne!(alternative, decoded);
                    p.encode(id, &alternative).unwrap();
                }
            }
            assert!(min == 0 || p.decode(id, min - 1).is_err(), "{id}");
            assert!(p.decode(id, max + 1).is_err());
            assert!(p.encode(id, &json!(-1)).is_err());
            assert!(p.encode(id, &json!(1.5)).is_err());
        }
        assert_eq!(seen.len(), 54);
        assert_eq!(
            outside,
            ["power.modePlugged", "power.modeBattery", "power.plan"]
        );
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

    #[test]
    fn a_critical_battery_action_skips_doing_nothing() {
        let id = "power.criticalActionBattery";
        let action = policy(id).unwrap();
        assert!(action.battery);
        assert!(action.decode(id, 0).unwrap_err().starts_with("3:"));
        for (value, index) in [(0, 1), (1, 2), (2, 3)] {
            assert_eq!(action.encode(id, &json!(value)), Ok(index));
            assert_eq!(action.decode(id, index), Ok(json!(value)));
            // Shutting down is never a sample.
            assert!(!test_alternatives(id, &json!(value)).contains(&json!(2)));
        }
        let low = policy("power.lowActionBattery").unwrap();
        assert_eq!(low.decode("power.lowActionBattery", 0), Ok(json!(0)));
    }

    #[test]
    fn contradictions_say_what_to_change_first() {
        let (levels, other, is_lower) = Range::of("power.criticalLevelBattery").unwrap();
        assert_eq!((other.as_str(), is_lower), ("power.lowLevelBattery", true));
        assert_eq!(levels.check(true, 5, 10, 10), Ok(()));
        assert_eq!(
            levels.check(true, 5, 11, 10).unwrap_err(),
            "3: The critical battery level (11%) cannot be above the low battery level (10%). Raise the low battery level first."
        );
        let (_, other, is_lower) = Range::of("power.lowLevelBattery").unwrap();
        assert_eq!(
            (other.as_str(), is_lower),
            ("power.criticalLevelBattery", false)
        );
        assert!(
            levels
                .check(false, 10, 4, 5)
                .unwrap_err()
                .ends_with("Lower the critical battery level first.")
        );
        let (states, other, is_lower) = Range::of("power.cpuMaxPlugged").unwrap();
        assert_eq!((other.as_str(), is_lower), ("power.cpuMinPlugged", false));
        assert_eq!(states.check(false, 100, 5, 5), Ok(()));
        assert!(
            states
                .check(false, 100, 99, 100)
                .unwrap_err()
                .starts_with("3:")
        );
        // A contradiction made elsewhere stays as it is, since undo could not restore it.
        let kept = states.check(false, 99, 100, 100).unwrap_err();
        assert!(
            kept.starts_with("3:") && kept.contains("already above"),
            "{kept}"
        );
        for range in &RANGES {
            for source in ["Battery", "Plugged"] {
                let lower = policy(&format!("{}{source}", range.lower));
                let upper = policy(&format!("{}{source}", range.upper));
                assert_eq!(lower.is_ok(), upper.is_ok());
            }
        }
        assert!(Range::of("power.cpuBoostPlugged").is_none());
    }

    #[test]
    fn a_battery_change_waits_if_windows_would_act_on_it_now() {
        assert!(acts_now(22, 25, 2));
        assert!(acts_now(25, 25, 3));
        assert!(!acts_now(26, 25, 2));
        assert!(
            !acts_now(3, 25, 0),
            "Doing nothing is harmless at any charge"
        );
    }

    #[test]
    fn mode_and_plan_are_independent_of_the_active_plan() {
        let guid = |text: &str| GUID::from_u128(u128::from_str_radix(text, 16).unwrap());
        assert_eq!(position(&MODES, &GUID::zeroed()), Ok(1));
        assert_eq!(
            position(&MODES, &guid("ded574b545a04f42873746345c09c238")),
            Ok(2)
        );
        assert_eq!(
            position(&PLANS, &guid("381b4222f69441f09685ff5bb260df2e")),
            Ok(1)
        );
        assert_eq!(
            position(&PLANS, &guid("8c5e7fdae8bf4a969a85a6e23a8c635c")),
            Ok(2)
        );
        // Vendor plans, unknown modes and a buffer Windows did not fill are custom values.
        for unknown in [GUID::from_u128(7), GUID::from_u128(u128::MAX)] {
            assert_eq!(position(&MODES, &unknown), Err(crate::custom()));
            assert_eq!(position(&PLANS, &unknown), Err(crate::custom()));
        }
        let plan = format!("{GUID_TYPICAL_POWER_SAVINGS:?}");
        for (id, scope) in [
            ("power.modePlugged", plan.as_str()),
            ("power.modeBattery", "power plan"),
            ("power.plan", "power mode"),
            ("power.plan", plan.as_str()),
        ] {
            let refused = write_checked(id, &json!(1), scope).unwrap_err();
            assert!(refused.starts_with("4:"), "{id}: {refused}");
            let invalid = write_checked(id, &json!(3), owner(id).unwrap()).unwrap_err();
            assert!(invalid.starts_with("2:"), "{id}: {invalid}");
            assert_eq!(test_alternatives(id, &json!(1)), [json!(0)]);
            assert_eq!(test_alternatives(id, &json!(2)), [json!(1)]);
        }
    }

    #[test]
    fn missing_rights_are_not_blamed_on_a_policy() {
        let error = |code| Error::from_hresult(WIN32_ERROR(code).to_hresult());
        let rights = refused(error(5));
        assert!(rights.starts_with("3:") && rights.contains("administrator"));
        assert_eq!(write_error("Write", error(5)), rights);
        let policy = refused(error(1260));
        assert!(policy.starts_with("3:") && policy.contains("policy"));
        // Anything else may have reached the plan before it failed.
        assert!(write_error("Write", error(31)).starts_with("5:"));
    }

    #[test]
    fn a_missing_mode_function_is_unavailable_and_never_a_state() {
        assert!(export(s!("PowerGetActiveScheme")).is_ok());
        let missing = export(s!("PowerModeOfTheFuture")).unwrap_err();
        assert!(missing.starts_with("3:"), "{missing}");
    }
}
