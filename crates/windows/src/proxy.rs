//! Which proxy the LAN settings of WinINet use: automatic detection, the saved server and the
//! saved setup script. A saved address is only checked for being there. No address, credential
//! or script is returned, stored or written. No connection or discovery on read.
//! https://learn.microsoft.com/windows/win32/api/wininet/ns-wininet-internet_per_conn_optionw
use crate::{Reading, custom, switch};
use serde_json::{Value, json};
use windows::Win32::{
    Foundation::{GlobalFree, HGLOBAL},
    Networking::WinInet::*,
};

fn option(flag: INTERNET_PER_CONN, value: u32) -> INTERNET_PER_CONN_OPTIONW {
    INTERNET_PER_CONN_OPTIONW {
        dwOption: flag,
        Value: INTERNET_PER_CONN_OPTIONW_0 { dwValue: value },
    }
}
fn list(item: &mut INTERNET_PER_CONN_OPTIONW) -> INTERNET_PER_CONN_OPTION_LISTW {
    INTERNET_PER_CONN_OPTION_LISTW {
        dwSize: size_of::<INTERNET_PER_CONN_OPTION_LISTW>() as u32,
        dwOptionCount: 1,
        pOptions: item,
        ..Default::default()
    }
}
fn query(item: &mut INTERNET_PER_CONN_OPTIONW) -> Result<(), String> {
    let mut options = list(item);
    let mut len = options.dwSize;
    // SAFETY: one live option and a live list, null connection selects the LAN.
    unsafe {
        InternetQueryOptionW(
            None,
            INTERNET_OPTION_PER_CONNECTION_OPTION,
            Some((&raw mut options).cast()),
            &mut len,
        )
    }
    .map_err(|e| crate::error("Windows proxy settings", e))
}
fn flags() -> Result<u32, String> {
    let mut item = option(INTERNET_PER_CONN(INTERNET_PER_CONN_FLAGS_UI), 0);
    query(&mut item)?;
    // SAFETY: FLAGS_UI returns a DWORD. No other arm of the union is read.
    let bits = unsafe { item.Value.dwValue };
    if bits
        & !(PROXY_TYPE_DIRECT
            | PROXY_TYPE_AUTO_DETECT
            | PROXY_TYPE_AUTO_PROXY_URL
            | PROXY_TYPE_PROXY)
        != 0
        || bits & PROXY_TYPE_DIRECT == 0
    {
        return Err(custom());
    }
    Ok(bits)
}

/// One switch: its flag and, unless it needs none, the address that has to be saved for it.
struct Way {
    flag: u32,
    address: Option<(INTERNET_PER_CONN, &'static str)>,
}
fn way(id: &str) -> Result<Way, String> {
    Ok(match id {
        "proxy.autoDetect" => Way {
            flag: PROXY_TYPE_AUTO_DETECT,
            address: None,
        },
        "proxy.server" => Way {
            flag: PROXY_TYPE_PROXY,
            address: Some((INTERNET_PER_CONN_PROXY_SERVER, "proxy server")),
        },
        "proxy.script" => Way {
            flag: PROXY_TYPE_AUTO_PROXY_URL,
            address: Some((INTERNET_PER_CONN_AUTOCONFIG_URL, "proxy script")),
        },
        _ => return Err("2: Unknown network setting.".into()),
    })
}
/// Whether Windows has an address for this. The text never leaves this function.
fn is_saved(kind: INTERNET_PER_CONN) -> Result<bool, String> {
    let mut item = option(kind, 0);
    item.Value.pszValue = windows::core::PWSTR::null();
    query(&mut item)?;
    // SAFETY: a text option returns null or a terminated string from GlobalAlloc that belongs
    // to the caller. It is looked at before it is freed once.
    unsafe {
        let text = item.Value.pszValue;
        if text.is_null() {
            return Ok(false);
        }
        let saved = *text.0 != 0;
        let _ = GlobalFree(Some(HGLOBAL(text.0.cast())));
        Ok(saved)
    }
}

/// Automatic detection is bound to the other two ways, as reviewed. The server and the script
/// have the LAN as their owner, so one draft can change several switches in a row.
fn scope(id: &str, bits: u32) -> String {
    if id == "proxy.autoDetect" {
        format!("LAN:{}", bits & !PROXY_TYPE_AUTO_DETECT)
    } else {
        "LAN".into()
    }
}
fn update(bits: u32, flag: u32, enabled: bool) -> u32 {
    if enabled { bits | flag } else { bits & !flag }
}
/// The state of one switch. Without an address there is nothing to turn on, and turning off a
/// switch that is on without one could not be undone.
fn state(bits: u32, way: &Way, saved: bool) -> Result<bool, String> {
    let on = bits & way.flag != 0;
    match way.address {
        Some((_, name)) if !saved => Err(if on {
            custom()
        } else {
            format!("3: No {name} is saved. Enter it in the Windows proxy settings first.")
        }),
        _ => Ok(on),
    }
}
fn current(id: &str) -> Result<(u32, u32, bool), String> {
    let way = way(id)?;
    let saved = way.address.map_or(Ok(true), |(kind, _)| is_saved(kind))?;
    let bits = flags()?;
    Ok((bits, way.flag, state(bits, &way, saved)?))
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    let (bits, _, on) = current(id)?;
    Ok(Reading::of(scope(id, bits), json!(on)))
}
pub(super) fn write_checked(id: &str, value: &Value, owner: &str) -> Result<(), String> {
    let enabled = switch(value)?;
    let (bits, flag, _) = current(id)?;
    if scope(id, bits) != owner {
        return Err("4: LAN proxy mode changed. Review again.".into());
    }
    let mut item = option(INTERNET_PER_CONN_FLAGS, update(bits, flag, enabled));
    let options = list(&mut item);
    // SAFETY: the single option and the list live until all synchronous calls return.
    // Notify and refresh carry no data and are issued only after an explicit write.
    unsafe {
        InternetSetOptionW(
            None,
            INTERNET_OPTION_PER_CONNECTION_OPTION,
            Some((&raw const options).cast()),
            options.dwSize,
        )
        .map_err(|e| crate::write_error("Windows proxy settings", e))?;
        for action in [INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_OPTION_REFRESH] {
            InternetSetOptionW(None, action, None, 0)
                .map_err(|e| format!("5: Proxy refresh failed: {e}"))?;
        }
    }
    Ok(())
}
pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("4: Review the current LAN settings first.".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    const IDS: [&str; 3] = ["proxy.autoDetect", "proxy.server", "proxy.script"];
    #[test]
    fn auto_detection_keeps_every_other_flag() {
        for value in 0..16 {
            for enabled in [false, true] {
                let next = update(value, PROXY_TYPE_AUTO_DETECT, enabled);
                assert_eq!(scope(IDS[0], value), scope(IDS[0], next));
                assert_eq!(next & 8 != 0, enabled);
            }
        }
        assert_ne!(scope(IDS[0], 1), scope(IDS[0], 3));
    }
    #[test]
    fn each_switch_changes_its_own_flag_only() {
        let flags = IDS.map(|id| way(id).unwrap().flag);
        assert_eq!(flags, [8, 2, 4]);
        for (id, flag) in IDS.into_iter().zip(flags) {
            for bits in 0..16 {
                let next = update(bits, flag, bits & flag == 0);
                assert_eq!(next ^ bits, flag);
                assert_eq!(scope(id, bits), scope(id, next));
            }
        }
        assert!(way("proxy.bypass").is_err());
    }
    #[test]
    fn a_switch_without_an_address_is_never_offered() {
        let server = way("proxy.server").unwrap();
        assert_eq!(state(3, &server, true), Ok(true));
        assert_eq!(state(1, &server, true), Ok(false));
        let missing = state(1, &server, false).unwrap_err();
        assert!(missing.starts_with("3: No proxy server is saved"));
        assert_eq!(state(3, &server, false), Err(custom()));
        assert_eq!(state(9, &way(IDS[0]).unwrap(), true), Ok(true));
    }
    #[test]
    fn a_write_needs_the_reviewed_owner_and_a_switch_value() {
        for id in IDS {
            assert!(write(id, &json!(true)).unwrap_err().starts_with("4:"));
            assert!(
                write_checked(id, &json!(1), "LAN")
                    .unwrap_err()
                    .starts_with("2:")
            );
        }
    }
}
