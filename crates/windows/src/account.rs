//! Account values that Microsoft publishes in its settings reference.
//! <https://learn.microsoft.com/windows/apps/develop/settings/settings-common>
//! <https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11>
//!
//! Only the rows of `look` and `apps` can be read or written. They are constants below
//! HKEY_CURRENT_USER with a documented meaning for every value. Nothing here accepts a
//! key, a name or data from a profile, the console or the user interface.
mod apps;
mod look;

use crate::{Reading, custom, registry, switch, word};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::LazyLock};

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
    let data = registry::word(entry.key, entry.name)?
        .ok_or("3: No saved Windows preference. Set it in Windows first.")?;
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
    registry::set_word(entry.key, entry.name, raw)?;
    registry::announce(entry.area);
    Ok(())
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
