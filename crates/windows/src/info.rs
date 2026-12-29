//! Read-only probes. A failed probe does not replace adjacent results.
use super::error;
use windows::{
    Networking::Connectivity::NetworkInformation,
    System::Profile::AnalyticsInfo,
    Win32::{
        Devices::Display::*,
        Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS},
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
    let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
            adapterId: target.adapterId,
            id: target.id,
        },
        ..Default::default()
    };
    // SAFETY: repr(C) header is the first field of the packet, which is writable
    // for the entire advertised size. Use the full packet pointer for provenance.
    if unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) } == 0 {
        let buf = &name.monitorFriendlyDeviceName;
        let n = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
        if n > 0 {
            return String::from_utf16_lossy(&buf[..n]);
        }
    }
    format!("{} {}", if fa { "نمایشگر" } else { "Display" }, index + 1)
}

fn displays(fa: bool) -> Result<String, String> {
    let flags = QDC_ONLY_ACTIVE_PATHS;
    // Buffer sizes can change during hot-plug. Bound retries to avoid
    // starving other reads during repeated topology changes.
    for _ in 0..3 {
        let (mut np, mut nm) = (0, 0);
        // SAFETY: each count has its own writable UINT. Returned lengths
        // are used as capacities for the immediately following query.
        unsafe { GetDisplayConfigBufferSizes(flags, &mut np, &mut nm) }
            .ok()
            .map_err(|e| error("GetDisplayConfigBufferSizes", e))?;
        if np == 0 || nm == 0 {
            return Err("3: No active displays".into());
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        // SAFETY: buffers match both input counts. The topology ID must be
        // null when requesting active paths.
        let result = unsafe {
            QueryDisplayConfig(
                flags,
                &mut np,
                paths.as_mut_ptr(),
                &mut nm,
                modes.as_mut_ptr(),
                None,
            )
        };
        if result == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if result != ERROR_SUCCESS {
            return Err(format!("3: QueryDisplayConfig ({})", result.0));
        }
        modes.truncate(nm as usize);
        let mut list = Vec::new();
        for (index, path) in paths.iter().take(np as usize).enumerate() {
            let mut line = display_name(&path.targetInfo, index, fa);
            // SAFETY: QDC_VIRTUAL_MODE_AWARE is absent, selecting modeInfoIdx.
            let i = unsafe { path.sourceInfo.Anonymous.modeInfoIdx } as usize;
            if let Some(mode) = modes
                .get(i)
                .filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)
            {
                // SAFETY: the sourceMode union member is selected by infoType.
                let source = unsafe { mode.Anonymous.sourceMode };
                line.push_str(&format!(" · {} × {}", source.width, source.height));
                let rate = path.targetInfo.refreshRate;
                if rate.Denominator != 0 && rate.Numerator != 0 {
                    line.push_str(&format!(
                        " · {:.2} Hz",
                        f64::from(rate.Numerator) / f64::from(rate.Denominator)
                    ));
                }
                if source.position.x == 0 && source.position.y == 0 {
                    line.push_str(if fa { " · اصلی" } else { " · Primary" });
                }
            } else {
                line.push_str(&format!(" · {}", unknown(fa)));
            }
            list.push(line)
        }
        if list.is_empty() {
            return Err("3: No active displays".into());
        }
        return Ok(list.join("\n"));
    }
    Err("3: Display configuration is changing. Refresh again.".into())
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
}
