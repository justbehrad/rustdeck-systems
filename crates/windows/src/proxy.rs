//! The LAN auto-detection flag in WinINet. No proxy addresses, credentials or PAC
//! scripts are read, accepted or written. No connect request or discovery on read.
//! https://learn.microsoft.com/windows/win32/api/wininet/ns-wininet-internet_per_conn_optionw
use crate::{Reading, custom, switch};
use serde_json::{Value, json};
use windows::Win32::Networking::WinInet::*;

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
fn flags(id: &str) -> Result<u32, String> {
    if id != "proxy.autoDetect" {
        return Err("2: Unknown network setting.".into());
    }
    let mut item = option(INTERNET_PER_CONN(INTERNET_PER_CONN_FLAGS_UI), 0);
    let mut options = list(&mut item);
    let mut len = options.dwSize;
    // SAFETY: one live option and a live list, null connection selects the LAN.
    unsafe {
        InternetQueryOptionW(
            None,
            INTERNET_OPTION_PER_CONNECTION_OPTION,
            Some((&raw mut options).cast()),
            &mut len,
        )
        .map_err(|e| crate::error("Windows proxy settings", e))?;
        // FLAGS_UI returns a DWORD. Other union arms are never queried.
        let bits = item.Value.dwValue;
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
}
fn scope(bits: u32) -> String {
    format!("LAN:{}", bits & !PROXY_TYPE_AUTO_DETECT)
}
fn update(bits: u32, enabled: bool) -> u32 {
    if enabled {
        bits | PROXY_TYPE_AUTO_DETECT
    } else {
        bits & !PROXY_TYPE_AUTO_DETECT
    }
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    let bits = flags(id)?;
    Ok(Reading::of(
        scope(bits),
        json!(bits & PROXY_TYPE_AUTO_DETECT != 0),
    ))
}
pub(super) fn write_checked(id: &str, value: &Value, owner: &str) -> Result<(), String> {
    let bits = flags(id)?;
    if scope(bits) != owner {
        return Err("4: LAN proxy mode changed. Review again.".into());
    }
    let mut item = option(INTERNET_PER_CONN_FLAGS, update(bits, switch(value)?));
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
    #[test]
    fn auto_detection_keeps_every_other_flag() {
        for value in 0..16 {
            for enabled in [false, true] {
                let next = update(value, enabled);
                assert_eq!(scope(value), scope(next));
                assert_eq!(next & 8 != 0, enabled);
            }
        }
        assert_ne!(scope(1), scope(3));
    }
}
