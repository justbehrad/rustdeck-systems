//! Overrides of the current user's regional format on Windows 11. The only
//! patterns changed are the two time formats, and only when that can be undone exactly:
//! https://learn.microsoft.com/windows/win32/intl/locale-information-constants
//! https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-setlocaleinfow
use crate::Reading;
use serde_json::{Value, json};
use windows::{
    Win32::{
        Foundation::{LPARAM, WPARAM},
        Globalization::{
            CAL_ICALINTVALUE, ENUM_ALL_CALENDARS, EnumCalendarInfoExEx, GetLocaleInfoEx,
            GetUserDefaultLocaleName, LOCALE_ICALENDARTYPE, LOCALE_ICURRDIGITS, LOCALE_ICURRENCY,
            LOCALE_IDIGITS, LOCALE_IDIGITSUBSTITUTION, LOCALE_IFIRSTDAYOFWEEK,
            LOCALE_IFIRSTWEEKOFYEAR, LOCALE_ILZERO, LOCALE_IMEASURE, LOCALE_INEGCURR,
            LOCALE_INEGNUMBER, LOCALE_IPAPERSIZE, LOCALE_NOUSEROVERRIDE, LOCALE_S1159,
            LOCALE_S2359, LOCALE_SDECIMAL, LOCALE_SGROUPING, LOCALE_SLIST, LOCALE_SMONDECIMALSEP,
            LOCALE_SMONGROUPING, LOCALE_SMONTHOUSANDSEP, LOCALE_SNEGATIVESIGN, LOCALE_SSHORTTIME,
            LOCALE_STHOUSAND, LOCALE_STIMEFORMAT, LOCALE_USER_DEFAULT, SetLocaleInfoW,
        },
        UI::WindowsAndMessaging::{
            HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
        },
    },
    core::{BOOL, Error, PCWSTR, w},
};

/// How the text Windows stores maps to a setting value.
#[derive(Clone, Copy)]
enum Form {
    /// The value is the number itself, written without leading zeros.
    Number,
    /// "0" is off and "1" is on.
    Flag,
    /// The value is the position of the text in this list.
    List(&'static [&'static str]),
}

// Letter, Legal, A3, A4. These Windows indexes are deliberately discontinuous.
const PAPER: &[&str] = &["1", "5", "8", "9"];
// CALID numbers in the order of the labels. 22 is Persian, 23 is Um al-Qura.
const CALENDARS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "22", "23",
];
const GROUPING: &[&str] = &["3;0", "3;2;0", "0", "3"];
const SYMBOLS: &[&str] = &[
    ".", ",", "\u{66B}", "\u{66C}", " ", "\u{A0}", "\u{202F}", "'", "\u{2019}", "/",
];
const LIST_SEPARATORS: &[&str] = &[",", ";", "\u{60C}", "\u{61B}"];
const NEGATIVE_SIGNS: &[&str] = &["-", "\u{2212}"];

fn field(id: &str) -> Result<(u32, Form), String> {
    use Form::{Flag, List, Number};
    Ok(match id {
        "region.firstDay" => (LOCALE_IFIRSTDAYOFWEEK, Number),
        "region.firstWeek" => (LOCALE_IFIRSTWEEKOFYEAR, Number),
        "region.calendar" => (LOCALE_ICALENDARTYPE, List(CALENDARS)),
        "region.measurement" => (LOCALE_IMEASURE, Number),
        "region.paper" => (LOCALE_IPAPERSIZE, List(PAPER)),
        "region.decimalSymbol" => (LOCALE_SDECIMAL, List(SYMBOLS)),
        "region.groupSymbol" => (LOCALE_STHOUSAND, List(SYMBOLS)),
        "region.numberGrouping" => (LOCALE_SGROUPING, List(GROUPING)),
        "region.listSeparator" => (LOCALE_SLIST, List(LIST_SEPARATORS)),
        "region.numberDigits" => (LOCALE_IDIGITS, Number),
        "region.currencyFormat" => (LOCALE_ICURRENCY, Number),
        "region.negativeCurrency" => (LOCALE_INEGCURR, Number),
        "region.currencyDecimalSymbol" => (LOCALE_SMONDECIMALSEP, List(SYMBOLS)),
        "region.currencyGroupSymbol" => (LOCALE_SMONTHOUSANDSEP, List(SYMBOLS)),
        "region.currencyGrouping" => (LOCALE_SMONGROUPING, List(GROUPING)),
        "region.currencyDigits" => (LOCALE_ICURRDIGITS, Number),
        "region.leadingZero" => (LOCALE_ILZERO, Flag),
        "region.negativeFormat" => (LOCALE_INEGNUMBER, Number),
        "region.negativeSign" => (LOCALE_SNEGATIVESIGN, List(NEGATIVE_SIGNS)),
        "region.digitShape" => (LOCALE_IDIGITSUBSTITUTION, Number),
        _ => return Err("3: Unknown regional setting".into()),
    })
}

/// The other symbol of a decimal and digit grouping pair.
fn partner(id: &str) -> Option<u32> {
    Some(match id {
        "region.decimalSymbol" => LOCALE_STHOUSAND,
        "region.groupSymbol" => LOCALE_SDECIMAL,
        "region.currencyDecimalSymbol" => LOCALE_SMONTHOUSANDSEP,
        "region.currencyGroupSymbol" => LOCALE_SMONDECIMALSEP,
        _ => return None,
    })
}

fn ensure_distinct(target: &str, other: &str) -> Result<(), String> {
    if target == other {
        return Err("3: The decimal symbol and the digit grouping symbol cannot be the same. Change the other one first.".into());
    }
    Ok(())
}

fn ensure_offered(target: &str, offered: &[u32]) -> Result<(), String> {
    if !offered.iter().any(|n| n.to_string() == target) {
        return Err("3: The current regional format does not offer this calendar.".into());
    }
    Ok(())
}

// Never normalize arbitrary custom formats into a value that could not be restored.
fn decode(id: &str, text: &str) -> Result<Value, String> {
    let value = match field(id)?.1 {
        Form::Number => {
            let raw: u32 = text.parse().map_err(|_| super::custom())?;
            if raw.to_string() != text {
                return Err(super::custom());
            }
            json!(raw)
        }
        Form::Flag => match text {
            "0" => json!(false),
            "1" => json!(true),
            _ => return Err(super::custom()),
        },
        Form::List(list) => json!(
            list.iter()
                .position(|&item| item == text)
                .ok_or_else(super::custom)?
        ),
    };
    domain::validate(id, &value).map_err(|_| super::custom())?;
    Ok(value)
}

fn encode(id: &str, value: &Value) -> Result<String, String> {
    domain::validate_write(id, value)?;
    Ok(match field(id)?.1 {
        Form::Number => super::word(value)?.to_string(),
        Form::Flag => u32::from(super::switch(value)?).to_string(),
        Form::List(list) => list
            .get(super::word(value)? as usize)
            .ok_or_else(super::custom)?
            .to_string(),
    })
}

// The 24-hour switch converts the long and the short time pattern together.
const CLOCK: &str = "region.clock24";

/// Where a 12-hour pattern puts AM/PM, and what separates it from the time.
#[derive(Debug, Clone, PartialEq)]
struct Marker {
    prefix: bool,
    gap: String,
}

/// Splits a time pattern into quoted literals, runs of one picture letter and
/// single other characters. `None` if a quote is left open.
fn tokens(pattern: &str) -> Option<Vec<&str>> {
    let mut out = Vec::new();
    let mut rest = pattern;
    while let Some(first) = rest.chars().next() {
        let end = if first == '\'' {
            rest[1..].find('\'')? + 2
        } else if "hHmst".contains(first) {
            rest.find(|c| c != first).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        out.push(&rest[..end]);
        rest = &rest[end..];
    }
    Some(out)
}

fn is_gap(token: &str) -> bool {
    matches!(token, " " | "\u{A0}" | "\u{202F}")
}

/// Removes AM/PM from either end of a 12-hour pattern and returns where it was.
fn to24(pattern: &str) -> Option<(String, Marker)> {
    let mut parts = tokens(pattern)?;
    if parts.iter().filter(|t| t.starts_with('t')).count() != 1
        || parts.iter().any(|t| t.starts_with('H'))
        || parts.iter().filter(|&&t| t == "h" || t == "hh").count() != 1
    {
        return None;
    }
    let prefix = parts.first() == Some(&"tt");
    if !prefix && parts.last() != Some(&"tt") {
        return None;
    }
    let at = |parts: &[&str]| if prefix { 0 } else { parts.len() - 1 };
    parts.remove(at(&parts));
    let mut gap = String::new();
    if parts.get(at(&parts)).is_some_and(|t| is_gap(t)) {
        gap = parts.remove(at(&parts)).into();
    }
    // A second space would end up leading or trailing in the 24-hour pattern.
    if parts.first().is_some_and(|t| is_gap(t)) || parts.last().is_some_and(|t| is_gap(t)) {
        return None;
    }
    let out = parts
        .iter()
        .map(|&t| match t {
            "h" => "H",
            "hh" => "HH",
            other => other,
        })
        .collect();
    Some((out, Marker { prefix, gap }))
}

fn to12(pattern: &str, marker: &Marker) -> Option<String> {
    let parts = tokens(pattern)?;
    if parts.iter().any(|t| t.starts_with(['h', 't']))
        || parts.iter().filter(|&&t| t == "H" || t == "HH").count() != 1
    {
        return None;
    }
    let time: String = parts
        .iter()
        .map(|&t| match t {
            "H" => "h",
            "HH" => "hh",
            other => other,
        })
        .collect();
    let gap = &marker.gap;
    Some(if marker.prefix {
        format!("tt{gap}{time}")
    } else {
        format!("{time}{gap}tt")
    })
}

/// The placement this locale uses itself, or "after a space" for 24-hour locales.
fn marker_for(locale_default: &str) -> Option<Marker> {
    if tokens(locale_default)?.iter().any(|t| t.starts_with('t')) {
        to24(locale_default).map(|(_, marker)| marker)
    } else {
        Some(Marker {
            prefix: false,
            gap: " ".into(),
        })
    }
}

/// Whether the pattern is 24-hour, and the same pattern in the other clock.
/// `None` unless converting back gives exactly the same text.
fn convert(pattern: &str, marker: &Marker) -> Option<(bool, String)> {
    if let Some(other) = to12(pattern, marker) {
        (to24(&other)?.0 == pattern).then_some((true, other))
    } else {
        let (other, _) = to24(pattern)?;
        (to12(&other, marker)? == pattern).then_some((false, other))
    }
}

/// The patterns to write for the requested clock; `None` if nothing changes.
fn clock_change(
    long: &str,
    short: &str,
    marker: &Marker,
    want24: bool,
) -> Result<Option<(String, String)>, String> {
    let (long24, long_other) = convert(long, marker).ok_or_else(super::custom)?;
    let (short24, short_other) = convert(short, marker).ok_or_else(super::custom)?;
    if long24 != short24 {
        return Err(super::custom());
    }
    Ok((long24 != want24).then_some((long_other, short_other)))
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

// Without LOCALE_NOUSEROVERRIDE this includes what the user has changed.
fn text(kind: u32) -> Result<String, String> {
    // Time patterns, the longest values here, have at most 80 characters.
    let mut buf = [0u16; 96];
    // SAFETY: a null name is LOCALE_NAME_USER_DEFAULT, and the caller owns the
    // writable UTF-16 buffer for the entire call.
    let count = unsafe { GetLocaleInfoEx(PCWSTR::null(), kind, Some(&mut buf)) };
    if count == 0 {
        return Err(super::error("GetLocaleInfoEx", Error::from_thread()));
    }
    if count < 1 || count as usize > buf.len() || buf[count as usize - 1] != 0 {
        return Err(super::custom());
    }
    String::from_utf16(&buf[..count as usize - 1]).map_err(|_| super::custom())
}

fn set(kind: u32, value: &str) -> Result<(), String> {
    let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
    // SAFETY: the input is a validated, terminated string borrowed only during the call.
    unsafe { SetLocaleInfoW(LOCALE_USER_DEFAULT, kind, PCWSTR(value.as_ptr())) }
        .map_err(|e| super::write_error("SetLocaleInfoW", e))
}

fn notify() {
    // SAFETY: the notification uses a static UTF-16 string and bounds the wait per
    // receiving window. Some apps refresh only on restart.
    unsafe {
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
}

unsafe extern "system" fn calendar(_: PCWSTR, id: u32, _: PCWSTR, found: LPARAM) -> BOOL {
    // SAFETY: `found` is the address of the Vec that offered_calendars keeps alive
    // and does not otherwise touch during the synchronous enumeration.
    unsafe { &mut *(found.0 as *mut Vec<u32>) }.push(id);
    true.into()
}

fn offered_calendars(locale: &str) -> Result<Vec<u32>, String> {
    let name: Vec<u16> = locale.encode_utf16().chain([0]).collect();
    let mut found = Vec::<u32>::new();
    // SAFETY: the name is terminated, the callback has the documented signature, and
    // both buffers outlive this call, which invokes the callback before it returns.
    unsafe {
        EnumCalendarInfoExEx(
            Some(calendar),
            PCWSTR(name.as_ptr()),
            ENUM_ALL_CALENDARS,
            PCWSTR::null(),
            CAL_ICALINTVALUE,
            LPARAM(&raw mut found as isize),
        )
    }
    .map_err(|e| super::error("EnumCalendarInfoExEx", e))?;
    Ok(found)
}

struct Clock {
    long: String,
    short: String,
    marker: Marker,
}

fn clock() -> Result<Clock, String> {
    Ok(Clock {
        long: text(LOCALE_STIMEFORMAT)?,
        short: text(LOCALE_SSHORTTIME)?,
        marker: marker_for(&text(LOCALE_STIMEFORMAT | LOCALE_NOUSEROVERRIDE)?)
            .ok_or_else(super::custom)?,
    })
}

fn current(id: &str) -> Result<Value, String> {
    if id != CLOCK {
        return decode(id, &text(field(id)?.0)?);
    }
    let now = clock()?;
    // Asking for 24 hours changes nothing exactly when it already is 24 hours.
    Ok(json!(
        clock_change(&now.long, &now.short, &now.marker, true)?.is_none()
    ))
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    let locale = user_locale()?;
    let value = current(id)?;
    if user_locale()? != locale {
        return Err("3: Regional format changed during the read. Refresh to retry.".into());
    }
    Ok(Reading::of(locale, value))
}

fn write_clock(want24: bool) -> Result<(), String> {
    let now = clock()?;
    let Some((long, short)) = clock_change(&now.long, &now.short, &now.marker, want24)? else {
        return Ok(());
    };
    if !want24 && (text(LOCALE_S1159)?.is_empty() || text(LOCALE_S2359)?.is_empty()) {
        return Err("3: This regional format has no AM and PM names, so the 12-hour clock would be ambiguous.".into());
    }
    set(LOCALE_STIMEFORMAT, &long)?;
    if let Err(failed) = set(LOCALE_SSHORTTIME, &short) {
        let restored = set(LOCALE_STIMEFORMAT, &now.long).is_ok()
            && text(LOCALE_STIMEFORMAT).as_ref() == Ok(&now.long)
            && text(LOCALE_SSHORTTIME).as_ref() == Ok(&now.short);
        notify();
        return Err(if restored {
            failed
        } else {
            "5: Only part of the time format was saved. Check the time formats in Windows.".into()
        });
    }
    notify();
    if text(LOCALE_STIMEFORMAT) != Ok(long) || text(LOCALE_SSHORTTIME) != Ok(short) {
        return Err(
            "5: The time formats were not saved as requested. Check them in Windows.".into(),
        );
    }
    Ok(())
}

pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    let target = if id == CLOCK {
        domain::validate_write(id, value)?;
        None
    } else {
        Some((field(id)?.0, encode(id, value)?))
    };
    let before = read(id)?;
    ensure_locale(before.scope.as_deref().unwrap_or_default(), scope)?;
    if before.value == *value {
        return Ok(());
    }
    match target {
        None => write_clock(super::switch(value)?)?,
        Some((kind, target)) => {
            if let Some(other) = partner(id) {
                ensure_distinct(&target, &text(other)?)?;
            }
            if kind == LOCALE_ICALENDARTYPE {
                ensure_offered(&target, &offered_calendars(scope)?)?;
            }
            set(kind, &target)?;
            notify();
        }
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
        for entry in entries().filter(|s| s.id != CLOCK) {
            let id = entry.id;
            assert!(entry.scoped && fields.insert(field(id).unwrap().0));
            let max = domain::numeric_bounds(id).map_or(1, |(_, n)| n);
            if let Form::List(list) = field(id).unwrap().1 {
                assert_eq!(list.len(), max as usize + 1, "{id}");
            }
            for n in 0..=max {
                let value = if id == "region.leadingZero" {
                    json!(n == 1)
                } else {
                    json!(n)
                };
                let raw = encode(id, &value).unwrap();
                // SetLocaleInfoW limits: nine characters for grouping, three otherwise.
                assert!(raw.encode_utf16().count() <= if raw.contains(';') { 9 } else { 3 });
                assert_eq!(decode(id, &raw), Ok(value));
            }
            assert!(encode(id, &json!(max + 1)).is_err());
            assert!(encode(id, &json!("1")).is_err());
            for custom in ["", "99", "007", "::", "3;1;0"] {
                assert!(decode(id, custom).is_err(), "{id} {custom}");
            }
        }
        assert_eq!(fields.len(), 20);
        assert!(field("region.datePattern").is_err());
    }

    #[test]
    fn typical_locale_data_is_represented_exactly() {
        // en-US, en-GB, de-DE, fr-FR, fa-IR, ar-SA, ko-KR, hi-IN style values.
        for (id, texts) in [
            ("region.decimalSymbol", &[".", ",", "\u{66B}", "/"][..]),
            ("region.groupSymbol", &[",", ".", "\u{202F}", "\u{66C}"]),
            ("region.numberGrouping", &["3;0", "3;2;0"]),
            ("region.listSeparator", &[",", ";", "\u{60C}", "\u{61B}"]),
            ("region.calendar", &["1", "22", "23", "6"]),
            ("region.negativeCurrency", &["0", "1", "8", "12", "15"]),
            ("region.negativeSign", &["-", "\u{2212}"]),
        ] {
            for &text in texts {
                let value = decode(id, text).unwrap();
                assert_eq!(encode(id, &value).as_deref(), Ok(text));
            }
        }
        assert_eq!(decode("region.calendar", "22"), Ok(json!(12)));
    }

    #[test]
    fn equal_symbols_and_missing_calendars_are_refused() {
        assert!(ensure_distinct(",", ",").unwrap_err().starts_with("3:"));
        assert!(ensure_distinct(",", ".").is_ok());
        assert!(ensure_offered("22", &[1, 22]).is_ok());
        assert!(ensure_offered("22", &[1, 2]).unwrap_err().starts_with("3:"));
    }

    #[test]
    fn clock_patterns_convert_only_when_reversible() {
        for (locale_default, twelve, day) in [
            ("h:mm:ss tt", "h:mm:ss tt", "H:mm:ss"),
            ("HH:mm:ss", "hh:mm:ss tt", "HH:mm:ss"),
            ("H:mm:ss", "h:mm tt", "H:mm"),
            ("hh:mm:ss tt", "hh:mm:ss\u{A0}tt", "HH:mm:ss"),
            ("tt h:mm:ss", "tt h:mm:ss", "H:mm:ss"),
            ("tth:mm:ss", "tth:mm", "H:mm"),
            ("HH:mm:ss", "hh.mm 'h' tt", "HH.mm 'h'"),
        ] {
            let mut marker = marker_for(locale_default).unwrap();
            if twelve.contains('\u{A0}') {
                marker.gap = "\u{A0}".into();
            }
            assert_eq!(convert(twelve, &marker), Some((false, day.into())));
            assert_eq!(convert(day, &marker), Some((true, twelve.into())));
        }
        let marker = marker_for("h:mm:ss tt").unwrap();
        for custom in [
            "tt h:mm",   // not where this locale puts it
            "h:mm  tt",  // two spaces
            "h 'tt' mm", // no real marker
            "h:mm t",
            "h:mm",
            "H:mm tt",
            "HH:mm 'open",
            "mm:ss",
            "H:HH",
        ] {
            assert_eq!(convert(custom, &marker), None, "{custom}");
        }
    }

    #[test]
    fn the_two_time_formats_change_together() {
        let marker = marker_for("h:mm:ss tt").unwrap();
        let change = |long, short, to| clock_change(long, short, &marker, to);
        assert_eq!(
            change("h:mm:ss tt", "h:mm tt", true),
            Ok(Some(("H:mm:ss".into(), "H:mm".into())))
        );
        assert_eq!(change("H:mm:ss", "H:mm", true), Ok(None));
        assert!(change("h:mm:ss tt", "H:mm", true).is_err());
        assert!(change("h:mm:ss tt", "h 'x'", true).is_err());
    }

    #[test]
    fn paper_indexes_are_sparse_and_invalid_values_stay_read_only() {
        assert_eq!(decode("region.paper", "9"), Ok(json!(3)));
        assert_eq!(encode("region.paper", &json!(1)).as_deref(), Ok("5"));
        assert!(decode("region.paper", "2").is_err());
        assert!(decode("region.leadingZero", "2").is_err());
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
                    domain::validate_write(entry.id, &observed.value).unwrap();
                    count += 1;
                }
                Err(error) => println!("{}: {error}", entry.id),
            }
        }
        println!("{count} readable regional preferences.");
        assert!(count > 0);
    }
}
