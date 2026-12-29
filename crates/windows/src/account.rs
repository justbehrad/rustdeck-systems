//! Account values that Microsoft publishes in its settings reference.
//! <https://learn.microsoft.com/windows/apps/develop/settings/settings-common>
//! <https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11>
//!
//! Only the rows of `look` and `apps` can be read or written. They are constants below
//! HKEY_CURRENT_USER with a documented meaning for every value. Nothing here accepts a
//! key, a name or data from a profile, the console or the user interface.
mod apps;
mod look;

use crate::{Reading, custom, switch, word};
use serde_json::{Value, json};
use std::{collections::BTreeMap, ffi::c_void, sync::LazyLock};
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM, WPARAM},
        System::Registry::{
            HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
            RegSetKeyValueW,
        },
        UI::WindowsAndMessaging::{
            HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
        },
    },
    core::{HSTRING, PCWSTR},
};

/// How a stored value maps to the setting.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code, reason = "remove when both tables have rows")]
enum Stored {
    /// A DWORD that is 1 for on and 0 for off.
    On,
    /// A DWORD that is 0 for on and 1 for off.
    Inverted,
    /// A DWORD used as it is. The domain table limits it.
    Number,
    /// Positions of a choice stand for these DWORDs.
    Words(&'static [u32]),
    /// Positions of a choice, or off and on, stand for these strings.
    Texts(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    id: &'static str,
    /// Below HKEY_CURRENT_USER.
    key: &'static str,
    name: &'static str,
    stored: Stored,
    /// What Windows does while the value is missing, as stored data. For texts it is the
    /// position in the list.
    default: u32,
    /// The area named in WM_SETTINGCHANGE, so running programs notice. Empty when Windows
    /// watches the key itself.
    area: &'static str,
}

static ENTRIES: LazyLock<BTreeMap<&'static str, &'static Entry>> = LazyLock::new(|| {
    look::ENTRIES
        .iter()
        .chain(apps::ENTRIES)
        .map(|entry| (entry.id, entry))
        .collect()
});

fn entry(id: &str) -> Result<&'static Entry, String> {
    ENTRIES
        .get(id)
        .copied()
        .ok_or_else(|| "3: Unknown setting".into())
}

fn load_word(entry: &Entry) -> Result<Option<u32>, String> {
    let (key, name) = (HSTRING::from(entry.key), HSTRING::from(entry.name));
    let mut data = 0_u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: both strings are terminated and outlive the call. The destination is an
    // aligned DWORD whose size is passed, and RRF_RT_REG_DWORD admits nothing else.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut data).cast::<c_void>()),
            Some(&raw mut size),
        )
    };
    match result {
        ERROR_SUCCESS => Ok(Some(data)),
        ERROR_FILE_NOT_FOUND => Ok(None),
        e => Err(super::error("RegGetValue", e.into())),
    }
}

fn load_text(entry: &Entry) -> Result<Option<String>, String> {
    let (key, name) = (HSTRING::from(entry.key), HSTRING::from(entry.name));
    let mut data = [0_u16; 260];
    let mut size = size_of_val(&data) as u32;
    // SAFETY: as above. The buffer size is passed in bytes and RegGetValueW terminates
    // the string or fails.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast::<c_void>()),
            Some(&raw mut size),
        )
    };
    match result {
        ERROR_SUCCESS => {
            let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
            Ok(Some(String::from_utf16_lossy(&data[..end])))
        }
        ERROR_FILE_NOT_FOUND => Ok(None),
        e => Err(super::error("RegGetValue", e.into())),
    }
}

/// Turns stored data into the value of the setting. Unknown data stays read-only.
fn decode(stored: Stored, data: u32) -> Result<Value, String> {
    Ok(match (stored, data) {
        (Stored::On, 0) | (Stored::Inverted, 1) => json!(false),
        (Stored::On, 1) | (Stored::Inverted, 0) => json!(true),
        (Stored::Number, n) => json!(n),
        (Stored::Words(words), n) => {
            json!(words.iter().position(|w| *w == n).ok_or_else(custom)?)
        }
        _ => return Err(custom()),
    })
}

fn position(id: &str, value: &Value) -> Result<usize, String> {
    if domain::choices(id).is_some() {
        word(value).map(|n| n as usize)
    } else {
        switch(value).map(usize::from)
    }
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    let entry = entry(id)?;
    if let Stored::Texts(texts) = entry.stored {
        let position = match load_text(entry)? {
            Some(text) => texts.iter().position(|t| *t == text).ok_or_else(custom)?,
            None => entry.default as usize,
        };
        return Ok(Reading::from(if domain::choices(id).is_some() {
            json!(position)
        } else {
            json!(position == 1)
        }));
    }
    decode(entry.stored, load_word(entry)?.unwrap_or(entry.default)).map(Reading::from)
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let entry = entry(id)?;
    let (kind, data) = match entry.stored {
        Stored::On => (REG_DWORD, u32::from(switch(value)?).to_le_bytes().to_vec()),
        Stored::Inverted => (REG_DWORD, u32::from(!switch(value)?).to_le_bytes().to_vec()),
        Stored::Number => (REG_DWORD, word(value)?.to_le_bytes().to_vec()),
        Stored::Words(words) => {
            let word = words.get(position(id, value)?).ok_or("2: Unknown choice")?;
            (REG_DWORD, word.to_le_bytes().to_vec())
        }
        Stored::Texts(texts) => {
            let text = texts.get(position(id, value)?).ok_or("2: Unknown choice")?;
            let units = text.encode_utf16().chain([0]);
            (REG_SZ, units.flat_map(u16::to_le_bytes).collect())
        }
    };
    let (key, name) = (HSTRING::from(entry.key), HSTRING::from(entry.name));
    // SAFETY: both strings are terminated, and data points to exactly the bytes whose
    // length is passed. Everything outlives this synchronous call.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            kind.0,
            Some(data.as_ptr().cast::<c_void>()),
            data.len() as u32,
        )
    }
    .ok()
    .map_err(|e| super::write_error("RegSetKeyValue", e))?;
    announce(entry.area);
    Ok(())
}

/// Tells running programs which area changed. The value is already stored, so a program
/// that does not answer in time is not an error.
fn announce(area: &str) {
    if area.is_empty() {
        return;
    }
    let area = HSTRING::from(area);
    // SAFETY: WM_SETTINGCHANGE carries a terminated string that User32 copies for each
    // receiver. It outlives this call, which waits a bounded time per window.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(PCWSTR(area.as_ptr()).0 as isize),
            SMTO_ABORTIFHUNG,
            100,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{Kind, settings};

    #[test]
    fn rows_stay_below_the_account_and_match_their_rules() {
        assert_eq!(ENTRIES.len(), look::ENTRIES.len() + apps::ENTRIES.len());
        let mut places = std::collections::BTreeSet::new();
        for entry in ENTRIES.values() {
            let id = entry.id;
            assert!(
                entry.key.starts_with("Software\\Microsoft\\")
                    || entry.key.starts_with("Control Panel\\"),
                "{id}"
            );
            // Policies belong to administrators. These two keys would change how
            // programs start or which program opens a file.
            let key = entry.key.to_ascii_lowercase();
            for forbidden in ["policies", "\\run", "classes", "userchoice", "winlogon"] {
                assert!(!key.contains(forbidden), "{id} uses {forbidden}");
            }
            assert!(places.insert((key, entry.name)), "{id} repeats a value");
            let spec = settings::find(id).unwrap_or_else(|| panic!("{id} has no rule"));
            match (entry.stored, spec.kind) {
                (Stored::On | Stored::Inverted, Kind::Switch) => assert!(entry.default <= 1),
                (Stored::Number, Kind::Number(low, high)) => {
                    assert!((low..=high).contains(&entry.default), "{id}")
                }
                (Stored::Words(words), Kind::Choice(labels)) => {
                    assert_eq!(words.len(), labels.len(), "{id}");
                    assert!(words.contains(&entry.default), "{id}");
                }
                (Stored::Texts(texts), Kind::Choice(labels)) => {
                    assert_eq!(texts.len(), labels.len(), "{id}");
                    assert!((entry.default as usize) < texts.len(), "{id}");
                }
                (Stored::Texts(texts), Kind::Switch) => {
                    assert!(texts.len() == 2 && entry.default <= 1, "{id}")
                }
                (stored, kind) => panic!("{id} stores {stored:?} but accepts {kind:?}"),
            }
        }
    }

    #[test]
    fn unknown_data_is_never_a_state() {
        assert_eq!(decode(Stored::On, 1), Ok(json!(true)));
        assert_eq!(decode(Stored::Inverted, 1), Ok(json!(false)));
        assert_eq!(decode(Stored::Words(&[0, 2]), 2), Ok(json!(1)));
        assert!(decode(Stored::On, 2).is_err());
        assert!(decode(Stored::Inverted, 9).is_err());
        assert!(decode(Stored::Words(&[0, 2]), 1).is_err());
    }
}
