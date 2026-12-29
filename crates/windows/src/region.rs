//! Independent numeric overrides of the current user's regional format on Windows 11.
//! Avoid the date/time patterns and dependent values listed by Microsoft:
//! https://learn.microsoft.com/windows/win32/intl/locale-information-constants
//! https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-setlocaleinfow
use crate::Reading;
use serde_json::{Value, json};
use windows::{
    Win32::{
        Foundation::{LPARAM, WPARAM},
        Globalization::{
            GetLocaleInfoEx, GetUserDefaultLocaleName, LOCALE_ICURRDIGITS, LOCALE_IDIGITS,
            LOCALE_IDIGITSUBSTITUTION, LOCALE_IFIRSTDAYOFWEEK, LOCALE_IFIRSTWEEKOFYEAR,
            LOCALE_ILZERO, LOCALE_IMEASURE, LOCALE_INEGNUMBER, LOCALE_IPAPERSIZE,
            LOCALE_USER_DEFAULT, SetLocaleInfoW,
        },
        UI::WindowsAndMessaging::{
            HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
        },
    },
    core::{Error, PCWSTR, w},
};

fn field(id: &str) -> Result<u32, String> {
    Ok(match id {
        "region.firstDay" => LOCALE_IFIRSTDAYOFWEEK,
        "region.firstWeek" => LOCALE_IFIRSTWEEKOFYEAR,
        "region.measurement" => LOCALE_IMEASURE,
        "region.paper" => LOCALE_IPAPERSIZE,
        "region.numberDigits" => LOCALE_IDIGITS,
        "region.currencyDigits" => LOCALE_ICURRDIGITS,
        "region.leadingZero" => LOCALE_ILZERO,
        "region.negativeFormat" => LOCALE_INEGNUMBER,
        "region.digitShape" => LOCALE_IDIGITSUBSTITUTION,
        _ => return Err("3: Unknown regional setting".into()),
    })
}

// Letter, Legal, A3, A4. These Windows indexes are deliberately discontinuous.
const PAPER: [u32; 4] = [1, 5, 8, 9];

fn decode(id: &str, raw: u32) -> Result<Value, String> {
    let value = match field(id)? {
        LOCALE_IPAPERSIZE => json!(
            PAPER
                .iter()
                .position(|&n| n == raw)
                .ok_or_else(super::custom)?
        ),
        LOCALE_ILZERO if raw <= 1 => json!(raw == 1),
        LOCALE_ILZERO => return Err(super::custom()),
        _ => json!(raw),
    };
    domain::validate(id, &value).map_err(|_| super::custom())?;
    Ok(value)
}

fn encode(id: &str, value: &Value) -> Result<u32, String> {
    domain::validate_write(id, value)?;
    match field(id)? {
        LOCALE_IPAPERSIZE => PAPER
            .get(super::word(value)? as usize)
            .copied()
            .ok_or_else(super::custom),
        LOCALE_ILZERO => Ok(u32::from(super::switch(value)?)),
        _ => super::word(value),
    }
}

fn user_locale() -> Result<String, String> {
    // LOCALE_NAME_MAX_LENGTH includes the terminator. A name distinguishes
    // custom locales that share one locale identifier.
    let mut name = [0u16; 85];
    // SAFETY: the OS writes at most name.len() characters and retains no pointer.
    let count = unsafe { GetUserDefaultLocaleName(&mut name) };
    if count == 0 {
        return Err(super::error(
            "GetUserDefaultLocaleName",
            Error::from_thread(),
        ));
    }
    if count <= 1 || count as usize > name.len() {
        return Err(super::custom());
    }
    String::from_utf16(&name[..count as usize - 1]).map_err(|_| super::custom())
}

fn ensure_locale(now: &str, scope: &str) -> Result<(), String> {
    if scope.is_empty() || now != scope {
        return Err(
            "4: Regional format changed. Review the current format before applying.".into(),
        );
    }
    Ok(())
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    let kind = field(id)?;
    let locale = user_locale()?;
    // LOCALE_NAME_USER_DEFAULT is null. Do not ignore user overrides.
    let mut buf = [0u16; 16];
    // SAFETY: the caller owns the writable UTF-16 buffer for the entire call.
    let count = unsafe { GetLocaleInfoEx(PCWSTR::null(), kind, Some(&mut buf)) };
    if count == 0 {
        return Err(super::error("GetLocaleInfoEx", Error::from_thread()));
    }
    // Supported values are exactly one ASCII digit plus NUL. Do not normalize
    // arbitrary custom formats into a value that could not be restored.
    if count != 2 || !(48..=57).contains(&buf[0]) || buf[1] != 0 {
        return Err(super::custom());
    }
    let value = decode(id, u32::from(buf[0] - 48))?;
    if user_locale()? != locale {
        return Err("3: Regional format changed during the read. Refresh to retry.".into());
    }
    Ok(Reading::of(locale, value))
}

pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    let kind = field(id)?;
    let raw = encode(id, value)?;
    let text: Vec<u16> = raw.to_string().encode_utf16().chain([0]).collect();
    let before = read(id)?;
    ensure_locale(before.scope.as_deref().unwrap_or_default(), scope)?;
    if before.value == *value {
        return Ok(());
    }
    // SAFETY: the input is a validated, terminated decimal string, borrowed
    // only during the call. The notification uses a static UTF-16 string and
    // bounds the wait per receiving window. Some apps refresh on restart.
    unsafe {
        SetLocaleInfoW(LOCALE_USER_DEFAULT, kind, PCWSTR(text.as_ptr()))
            .map_err(|e| super::write_error("SetLocaleInfoW", e))?;
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("intl").0 as isize),
            SMTO_ABORTIFHUNG,
            100,
            None,
        );
    }
    if user_locale().as_deref() != Ok(scope) {
        return Err("5: Regional format changed after saving. Check your current settings.".into());
    }
    Ok(())
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    write_checked(id, value, &user_locale()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entries() -> impl Iterator<Item = &'static domain::settings::Spec> {
        domain::settings::all().filter(|s| s.id.starts_with("region."))
    }

    #[test]
    fn regional_choices_roundtrip_each_override_in_its_own_scope() {
        let mut fields = std::collections::BTreeSet::new();
        for entry in entries() {
            let id = entry.id;
            assert!(entry.scoped && fields.insert(field(id).unwrap()));
            let max = domain::numeric_bounds(id).map_or(1, |(_, n)| n);
            for n in 0..=max {
                let value = if id == "region.leadingZero" {
                    json!(n == 1)
                } else {
                    json!(n)
                };
                let raw = encode(id, &value).unwrap();
                assert!(raw <= 9);
                assert_eq!(decode(id, raw), Ok(value));
            }
            assert!(encode(id, &json!(max + 1)).is_err());
            assert!(encode(id, &json!("1")).is_err());
            assert!(decode(id, 10).is_err());
        }
        assert_eq!(fields.len(), 9);
        assert!(field("region.datePattern").is_err());
    }

    #[test]
    fn paper_indexes_are_sparse_and_invalid_values_stay_read_only() {
        assert_eq!(decode("region.paper", 9), Ok(json!(3)));
        assert_eq!(encode("region.paper", &json!(1)), Ok(5));
        assert!(decode("region.paper", 2).is_err());
        assert!(decode("region.leadingZero", 2).is_err());
    }

    #[test]
    fn a_locale_change_blocks_apply_even_when_values_match() {
        assert!(ensure_locale("en-US", "en-US").is_ok());
        assert!(ensure_locale("fa-IR", "en-US").is_err());
        assert!(ensure_locale("", "").is_err());
    }

    #[test]
    #[ignore = "read-only check of regional preferences"]
    fn live_region_formats() {
        let mut count = 0;
        for entry in entries() {
            match read(entry.id) {
                Ok(observed) => {
                    assert_eq!(
                        observed.scope.as_deref(),
                        Some(user_locale().unwrap().as_str())
                    );
                    encode(entry.id, &observed.value).unwrap();
                    count += 1;
                }
                Err(error) => println!("{}: {error}", entry.id),
            }
        }
        println!("{count} readable regional preferences.");
        assert!(count > 0);
    }
}
