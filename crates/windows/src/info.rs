//! Read-only probes. A failed probe does not replace adjacent results.
use super::{error, screen};
use std::collections::BTreeSet;
use windows::{
    Networking::Connectivity::NetworkInformation,
    System::Profile::AnalyticsInfo,
    Win32::{
        Devices::Display::*,
        Graphics::Gdi::{
            DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW,
        },
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            SystemInformation::*,
        },
    },
    core::PCWSTR,
};

fn status() -> Result<SYSTEM_POWER_STATUS, String> {
    let mut result = SYSTEM_POWER_STATUS::default();
    // SAFETY: result is a writable SYSTEM_POWER_STATUS for the duration of the call.
    unsafe { GetSystemPowerStatus(&mut result) }.map_err(|e| error("GetSystemPowerStatus", e))?;
    Ok(result)
}

fn source(status: &SYSTEM_POWER_STATUS) -> Result<Option<bool>, String> {
    match (status.BatteryFlag, status.ACLineStatus) {
        (255, _) => Err("3: Battery status unknown".into()),
        (flags, _) if flags & 128 != 0 => Ok(None),
        (_, 0) => Ok(Some(false)),
        (_, 1) => Ok(Some(true)),
        _ => Err("3: Power source unknown".into()),
    }
}

/// Some(true) = AC, Some(false) = battery, None = no battery installed.
/// Unavailable readings are errors and must never trigger power automations.
pub fn power() -> Result<Option<bool>, String> {
    source(&status()?)
}

fn power_text(status: &SYSTEM_POWER_STATUS, fa: bool) -> String {
    match status.ACLineStatus {
        0 => {
            if fa {
                "باتری"
            } else {
                "Battery"
            }
        }
        1 => {
            if fa {
                "برق شهری"
            } else {
                "AC"
            }
        }
        _ => unknown(fa),
    }
    .into()
}

fn unknown(fa: bool) -> &'static str {
    if fa { "نامشخص" } else { "Unknown" }
}

fn battery_text(status: &SYSTEM_POWER_STATUS, fa: bool) -> String {
    if status.BatteryFlag != 255 && status.BatteryFlag & 128 != 0 {
        return if fa {
            "بدون باتری"
        } else {
            "No battery"
        }
        .into();
    }
    if status.BatteryLifePercent > 100 {
        return unknown(fa).into();
    }
    let charging = if status.BatteryFlag != 255 && status.BatteryFlag & 8 != 0 {
        if fa {
            " · در حال شارژ"
        } else {
            " · Charging"
        }
    } else {
        ""
    };
    format!("{}%{charging}", status.BatteryLifePercent)
}

fn build() -> Result<String, String> {
    let family = AnalyticsInfo::VersionInfo()
        .and_then(|v| v.DeviceFamilyVersion())
        .map_err(|e| error("DeviceFamilyVersion", e))?
        .to_string();
    let version = family.parse::<u64>().map_err(|_| "3: Build unavailable")?;
    Ok(format!(
        "{}.{}.{}.{}",
        version >> 48,
        version >> 32 & 0xffff,
        version >> 16 & 0xffff,
        version & 0xffff
    ))
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1_073_741_824.0)
}

fn memory() -> Result<String, String> {
    let mut state = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: dwLength covers the complete writable buffer.
    unsafe { GlobalMemoryStatusEx(&mut state) }.map_err(|e| error("GlobalMemoryStatusEx", e))?;
    Ok(gib(state.ullTotalPhys))
}

fn storage() -> Result<String, String> {
    let mut path = [0u16; 260];
    let mut available = 0;
    // SAFETY: GetWindowsDirectoryW receives a bounded slice. A successful,
    // nontruncated result is NUL terminated. GetDiskFreeSpaceExW does not retain it.
    unsafe {
        let n = GetWindowsDirectoryW(Some(&mut path)) as usize;
        if n == 0 || n >= path.len() {
            return Err("3: Windows directory unavailable".into());
        }
        GetDiskFreeSpaceExW(PCWSTR(path.as_ptr()), Some(&mut available), None, None)
            .map_err(|e| error("GetDiskFreeSpaceExW", e))?;
    }
    Ok(gib(available))
}

fn network(fa: bool) -> Result<String, String> {
    // Query only the preferred local connection profile. Do not fetch an
    // SSID, enumerate networks, or send a connectivity probe.
    let profile = NetworkInformation::GetInternetConnectionProfile()
        .map_err(|e| error("Connection profile unavailable", e))?;
    if profile.IsWlanConnectionProfile().unwrap_or(false) {
        return Ok("Wi-Fi".into());
    }
    if profile.IsWwanConnectionProfile().unwrap_or(false) {
        return Ok(if fa {
            "داده همراه"
        } else {
            "Cellular"
        }
        .into());
    }
    let code = profile
        .NetworkAdapter()
        .and_then(|a| a.IanaInterfaceType())
        .map_err(|e| error("IanaInterfaceType", e))?;
    Ok(match code {
        6 => "Ethernet".into(),
        71 => "Wi-Fi".into(),
        131 => if fa { "تونل شبکه" } else { "Tunnel" }.into(),
        other => format!("IANA {other}"),
    })
}

fn display_name(target: &DISPLAYCONFIG_PATH_TARGET_INFO, index: usize, fa: bool) -> String {
    screen::target(target)
        .map(|name| screen::text(&name.monitorFriendlyDeviceName))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("{} {}", if fa { "نمایشگر" } else { "Display" }, index + 1))
}

/// Refresh rates Windows offers for the current resolution of a display, and the current one.
fn rates(area: &str) -> Option<(BTreeSet<u32>, u32)> {
    // Far more than any driver lists. It only bounds the loop.
    const MODES: u32 = 4096;
    let area: Vec<u16> = area.encode_utf16().chain([0]).collect();
    let mode = |index| {
        let mut mode = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        // SAFETY: the name is NUL terminated. dmSize is the size of the writable structure, and
        // no room for private driver data is announced.
        unsafe { EnumDisplaySettingsW(PCWSTR(area.as_ptr()), index, &mut mode) }
            .as_bool()
            .then_some(mode)
    };
    // SAFETY: for a display this member of the union holds the flags, such as interlaced.
    let kind = |mode: &DEVMODEW| {
        let flags = unsafe { mode.Anonymous2.dmDisplayFlags };
        (
            mode.dmPelsWidth,
            mode.dmPelsHeight,
            mode.dmBitsPerPel,
            flags,
        )
    };
    let current = mode(ENUM_CURRENT_SETTINGS)?;
    let rates = (0..MODES)
        .map_while(|index| mode(ENUM_DISPLAY_SETTINGS_MODE(index)))
        .filter(|mode| kind(mode) == kind(&current))
        .map(|mode| mode.dmDisplayFrequency)
        .collect();
    Some((rates, current.dmDisplayFrequency))
}

/// 0 and 1 stand for the default of the hardware, so they are no rate to show.
fn rate_text(rates: &BTreeSet<u32>, current: u32, fa: bool) -> Option<String> {
    let list: Vec<_> = rates
        .iter()
        .filter(|rate| **rate > 1)
        .map(|rate| match (*rate == current, fa) {
            (false, _) => format!("{rate} Hz"),
            (true, false) => format!("{rate} Hz (current)"),
            (true, true) => format!("{rate} Hz (فعلی)"),
        })
        .collect();
    (!list.is_empty()).then(|| {
        if fa {
            format!("نرخ‌های ممکن: {}", list.join("، "))
        } else {
            format!("Available rates: {}", list.join(", "))
        }
    })
}

/// High dynamic range through Windows.Graphics.Display. The windows crate has it behind features
/// this crate does not enable, so the interfaces are declared here. Each one extends
/// IInspectable, whose three methods follow those of IUnknown.
mod color {
    // Names are those of the documented interfaces.
    #![allow(non_snake_case)]
    use std::{ffi::c_void, ptr::null_mut};
    use windows::Win32::{Graphics::Gdi::HMONITOR, System::WinRT::RoGetActivationFactory};
    use windows_core::{Error, GUID, HRESULT, HSTRING, Interface};

    /// For desktop apps since Windows 11, build 22621.
    #[windows_core::interface("7449121c-382b-4705-8da7-a795ba482013")]
    unsafe trait IDisplayInformationStaticsInterop: windows_core::IUnknown {
        fn GetIids(&self, count: *mut u32, ids: *mut *mut GUID) -> HRESULT;
        fn GetRuntimeClassName(&self, name: *mut *mut c_void) -> HRESULT;
        fn GetTrustLevel(&self, level: *mut i32) -> HRESULT;
        fn GetForWindow(
            &self,
            window: *mut c_void,
            id: *const GUID,
            display: *mut *mut c_void,
        ) -> HRESULT;
        fn GetForMonitor(
            &self,
            monitor: HMONITOR,
            id: *const GUID,
            display: *mut *mut c_void,
        ) -> HRESULT;
    }
    #[windows_core::interface("3a5442dc-2cde-4a8d-80d1-21dc5adcc1aa")]
    unsafe trait IDisplayInformation5: windows_core::IUnknown {
        fn GetIids(&self, count: *mut u32, ids: *mut *mut GUID) -> HRESULT;
        fn GetRuntimeClassName(&self, name: *mut *mut c_void) -> HRESULT;
        fn GetTrustLevel(&self, level: *mut i32) -> HRESULT;
        fn GetAdvancedColorInfo(&self, info: *mut *mut c_void) -> HRESULT;
    }
    #[windows_core::interface("8797dcfb-b229-4081-ae9a-2cc85e34ad6a")]
    unsafe trait IAdvancedColorInfo: windows_core::IUnknown {
        fn GetIids(&self, count: *mut u32, ids: *mut *mut GUID) -> HRESULT;
        fn GetRuntimeClassName(&self, name: *mut *mut c_void) -> HRESULT;
        fn GetTrustLevel(&self, level: *mut i32) -> HRESULT;
        fn CurrentAdvancedColorKind(&self, kind: *mut i32) -> HRESULT;
        fn RedPrimary(&self, point: *mut c_void) -> HRESULT;
        fn GreenPrimary(&self, point: *mut c_void) -> HRESULT;
        fn BluePrimary(&self, point: *mut c_void) -> HRESULT;
        fn WhitePoint(&self, point: *mut c_void) -> HRESULT;
        fn MaxLuminanceInNits(&self, nits: *mut f32) -> HRESULT;
        fn MinLuminanceInNits(&self, nits: *mut f32) -> HRESULT;
        fn MaxAverageFullFrameLuminanceInNits(&self, nits: *mut f32) -> HRESULT;
        fn SdrWhiteLevelInNits(&self, nits: *mut f32) -> HRESULT;
        fn IsHdrMetadataFormatCurrentlySupported(&self, format: i32, known: *mut bool) -> HRESULT;
        fn IsAdvancedColorKindAvailable(&self, kind: i32, available: *mut bool) -> HRESULT;
    }

    /// AdvancedColorKind
    pub const WIDE: i32 = 1;
    pub const HIGH: i32 = 2;

    fn owned<T: Interface>(pointer: *mut c_void) -> windows_core::Result<T> {
        if pointer.is_null() {
            return Err(Error::empty());
        }
        // SAFETY: a successful call below returned this pointer to the interface T with a
        // reference for its caller.
        Ok(unsafe { T::from_raw(pointer) })
    }

    /// What Windows uses on the display now, and whether it can use high dynamic range.
    pub fn read(monitor: HMONITOR) -> windows_core::Result<(i32, bool)> {
        let class = HSTRING::from("Windows.Graphics.Display.DisplayInformation");
        let (mut display, mut info) = (null_mut(), null_mut());
        let (mut kind, mut available) = (0, false);
        // SAFETY: WindowsProvider keeps the apartment alive. Every result has its own writable
        // variable of the documented type, and `owned` releases the returned objects.
        unsafe {
            let factory: IDisplayInformationStaticsInterop = RoGetActivationFactory(&class)?;
            factory
                .GetForMonitor(monitor, &IDisplayInformation5::IID, &mut display)
                .ok()?;
            let display: IDisplayInformation5 = owned(display)?;
            display.GetAdvancedColorInfo(&mut info).ok()?;
            let info: IAdvancedColorInfo = owned(info)?;
            info.CurrentAdvancedColorKind(&mut kind).ok()?;
            info.IsAdvancedColorKindAvailable(HIGH, &mut available)
                .ok()?;
        }
        Ok((kind, available))
    }
}

fn color_text(kind: i32, available: bool, fa: bool) -> &'static str {
    match (kind, available, fa) {
        (color::HIGH, _, false) => "HDR on",
        (color::HIGH, _, true) => "HDR روشن",
        (color::WIDE, true, false) => "HDR supported, off · Wide color on",
        (color::WIDE, true, true) => "HDR پشتیبانی می‌شود، خاموش · رنگ گسترده روشن",
        (color::WIDE, false, false) => "No HDR · Wide color on",
        (color::WIDE, false, true) => "بدون HDR · رنگ گسترده روشن",
        (_, true, false) => "HDR supported, off",
        (_, true, true) => "HDR پشتیبانی می‌شود، خاموش",
        (_, false, false) => "No HDR",
        (_, false, true) => "بدون HDR",
    }
}

fn displays(fa: bool) -> Result<String, String> {
    let (paths, modes) = screen::active()?;
    let names: Vec<_> = paths
        .iter()
        .map(|path| screen::area(&path.sourceInfo))
        .collect();
    let areas = screen::areas();
    let mut list = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        let mut line = vec![display_name(&path.targetInfo, index, fa)];
        // SAFETY: QDC_VIRTUAL_MODE_AWARE is absent, selecting modeInfoIdx.
        let i = unsafe { path.sourceInfo.Anonymous.modeInfoIdx } as usize;
        if let Some(mode) = modes
            .get(i)
            .filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)
        {
            // SAFETY: the sourceMode union member is selected by infoType.
            let source = unsafe { mode.Anonymous.sourceMode };
            line.push(format!("{} × {}", source.width, source.height));
            let rate = path.targetInfo.refreshRate;
            if rate.Denominator != 0 && rate.Numerator != 0 {
                line.push(format!(
                    "{:.2} Hz",
                    f64::from(rate.Numerator) / f64::from(rate.Denominator)
                ));
            }
            if source.position.x == 0 && source.position.y == 0 {
                line.push(if fa { "اصلی" } else { "Primary" }.into());
            }
        } else {
            line.push(unknown(fa).into());
        }
        // What cannot be read is left out. Nothing here is a guess.
        if let Some(name) = &names[index] {
            line.extend(rates(name).and_then(|(rates, now)| rate_text(&rates, now, fa)));
            // Duplicated displays share one area, whose color says nothing about a single one.
            let alone = names.iter().filter(|other| *other == &names[index]).count() == 1;
            line.extend(
                areas
                    .iter()
                    .find(|area| alone && area.name == *name)
                    .and_then(|area| color::read(area.monitor).ok())
                    .map(|(kind, available)| color_text(kind, available, fa).into()),
            );
        }
        list.push(line.join(" · "))
    }
    if list.is_empty() {
        return Err("3: No active displays".into());
    }
    Ok(list.join("\n"))
}

pub(super) fn all(fa: bool) -> Vec<(String, Result<String, String>)> {
    let power = status();
    vec![
        ("build".into(), build()),
        ("memory".into(), memory()),
        ("storage".into(), storage()),
        ("power".into(), power.clone().map(|p| power_text(&p, fa))),
        ("battery".into(), power.map(|p| battery_text(&p, fa))),
        ("network".into(), network(fa)),
        ("display".into(), displays(fa)),
    ]
}

pub(super) fn one(key: &str, fa: bool) -> Result<String, String> {
    match key.strip_prefix("info.").unwrap_or(key) {
        "build" => build(),
        "memory" => memory(),
        "storage" => storage(),
        "power" => status().map(|p| power_text(&p, fa)),
        "battery" => status().map(|p| battery_text(&p, fa)),
        "network" => network(fa),
        "display" => displays(fa),
        _ => Err("2: Unknown information source".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery_absence_is_distinct_from_unknown() {
        let mut s = SYSTEM_POWER_STATUS {
            ACLineStatus: 1,
            BatteryFlag: 128,
            BatteryLifePercent: 255,
            ..Default::default()
        };
        assert_eq!(source(&s).unwrap(), None);
        assert_eq!(battery_text(&s, false), "No battery");
        s.BatteryFlag = 255;
        assert!(source(&s).is_err());
        assert_eq!(battery_text(&s, true), "نامشخص");
        s.BatteryFlag = 1;
        assert_eq!(source(&s).unwrap(), Some(true));
        s.ACLineStatus = 0;
        assert_eq!(source(&s).unwrap(), Some(false));
        s.ACLineStatus = 255;
        assert!(source(&s).is_err());
    }

    #[test]
    fn refresh_rates_mark_the_current_one_and_hide_placeholders() {
        let rates = BTreeSet::from([144, 60, 50, 1, 0]);
        assert_eq!(
            rate_text(&rates, 60, false).unwrap(),
            "Available rates: 50 Hz, 60 Hz (current), 144 Hz"
        );
        assert_eq!(
            rate_text(&rates, 60, true).unwrap(),
            "نرخ‌های ممکن: 50 Hz، 60 Hz (فعلی)، 144 Hz"
        );
        // Windows can use a rate that it does not list, then none is marked.
        assert!(!rate_text(&rates, 59, false).unwrap().contains("current"));
        assert_eq!(rate_text(&BTreeSet::from([0, 1]), 1, false), None);
        assert_eq!(rate_text(&BTreeSet::new(), 60, false), None);
    }

    #[test]
    fn color_text_separates_support_from_state() {
        assert_eq!(color_text(0, false, false), "No HDR");
        assert_eq!(color_text(0, true, false), "HDR supported, off");
        assert_eq!(color_text(color::HIGH, true, false), "HDR on");
        for (kind, available) in [(0, false), (0, true), (1, false), (1, true), (2, true)] {
            let [en, fa] = [false, true].map(|fa| color_text(kind, available, fa));
            assert!(en.is_ascii() || en.contains('·'), "{en}");
            assert!(fa.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c)));
        }
    }

    #[test]
    #[ignore = "prints the display text and its cost on an interactive Windows desktop"]
    fn live_display_text() {
        let _provider = crate::WindowsProvider::new().unwrap();
        for area in screen::areas() {
            let begin = std::time::Instant::now();
            let found = rates(&area.name);
            println!("{} {found:?} [{:.1?}]", area.name, begin.elapsed());
            let begin = std::time::Instant::now();
            let found = color::read(area.monitor);
            println!("{} {found:?} [{:.1?}]", area.name, begin.elapsed());
        }
        for fa in [false, true, false] {
            let begin = std::time::Instant::now();
            let text = displays(fa);
            println!("{text:?} [{:.1?}]", begin.elapsed());
        }
    }
}
