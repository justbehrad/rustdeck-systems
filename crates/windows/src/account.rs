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
            HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW,
        },
        UI::WindowsAndMessaging::{
            HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
        },
    },
    core::{HSTRING, PCWSTR},
};

/// How a stored value maps to the setting.
#[derive(Debug, Clone, Copy)]
enum Stored {
    /// A DWORD that is 1 for on and 0 for off.
    On,
    /// A DWORD that is 0 for on and 1 for off.
    Inverted,
    /// Positions of a choice stand for these DWORDs.
    Words(&'static [u32]),
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    id: &'static str,
    /// Below HKEY_CURRENT_USER.
    key: &'static str,
    name: &'static str,
    stored: Stored,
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

/// Turns stored data into the value of the setting. Unknown data stays read-only.
fn decode(stored: Stored, data: u32) -> Result<Value, String> {
    Ok(match (stored, data) {
        (Stored::On, 0) | (Stored::Inverted, 1) => json!(false),
        (Stored::On, 1) | (Stored::Inverted, 0) => json!(true),
        (Stored::Words(words), n) => {
            json!(words.iter().position(|w| *w == n).ok_or_else(custom)?)
        }
        _ => return Err(custom()),
    })
}

fn current(entry: &Entry) -> Result<Value, String> {
    let data =
        load_word(entry)?.ok_or("3: No saved Windows preference. Set it in Windows first.")?;
    decode(entry.stored, data)
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    current(entry(id)?).map(Reading::from)
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let entry = entry(id)?;
    current(entry)?;
    let raw = match entry.stored {
        Stored::On => u32::from(switch(value)?),
        Stored::Inverted => u32::from(!switch(value)?),
        Stored::Words(words) => *words
            .get(word(value)? as usize)
            .ok_or("2: Unknown choice")?,
    };
    let kind = REG_DWORD;
    let data = raw.to_le_bytes();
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
                (Stored::On | Stored::Inverted, Kind::Switch) => (),
                (Stored::Words(words), Kind::Choice(labels)) => {
                    assert_eq!(words.len(), labels.len(), "{id}");
                    for (n, w) in words.iter().enumerate() {
                        assert_eq!(decode(entry.stored, *w), Ok(json!(n)));
                    }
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
