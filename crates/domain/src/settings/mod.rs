//! What every direct setting accepts.
//!
//! This table is the only place that decides which values are valid. The catalog names the
//! same identifiers, the Windows adapter reads and writes them, and the desktop app, the
//! console, profiles and undo all ask here. A setting needs one line in the file of its
//! area, one catalog row with both languages and one entry in its Windows module.
use std::{collections::BTreeMap, sync::LazyLock};

mod accessibility;
mod apps;
mod audio;
mod devices;
mod effects;
mod explorer;
mod look;
mod network;
mod power;
mod radio;
mod region;
mod screen;
mod system;
mod touchpad;

/// A label in English and Persian.
pub type Label = (&'static str, &'static str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Switch,
    /// Both ends are included. Ranges are intentionally conservative. A custom value
    /// outside them stays read-only, so nothing we could not restore is overwritten.
    Number(u32, u32),
    /// The stored value is the position in this list.
    Choice(&'static [Label]),
    /// Vertical scrolling moves by a number of lines or by a page.
    Lines,
}

/// Why a change needs its own acknowledgement before it is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Caution {
    /// Typing, clicking or pointing responds differently, RustDeck included.
    Input,
    /// A wireless keyboard, mouse, headset or the network can disconnect.
    Connection,
    /// The computer or the account is less protected.
    Protection,
    /// Unmuting the default input can expose sound to apps with microphone access.
    Microphone,
    /// Detection, a saved server or a script decides which proxy Windows uses.
    Proxy,
}

#[derive(Debug, Clone, Copy)]
pub struct Spec {
    pub id: &'static str,
    pub kind: Kind,
    /// The switch position that needs an acknowledgement, with its reason.
    pub caution: Option<(Caution, bool)>,
    /// Whether a raw reading also names what the value belongs to, such as a power plan
    /// or a device. A different owner is a conflict, even if the value is the same.
    pub scoped: bool,
}

const fn spec(id: &'static str, kind: Kind) -> Spec {
    Spec {
        id,
        kind,
        caution: None,
        scoped: false,
    }
}
const fn switch(id: &'static str) -> Spec {
    spec(id, Kind::Switch)
}
const fn number(id: &'static str, low: u32, high: u32) -> Spec {
    spec(id, Kind::Number(low, high))
}
const fn choice(id: &'static str, labels: &'static [Label]) -> Spec {
    spec(id, Kind::Choice(labels))
}
impl Spec {
    const fn caution(self, reason: Caution, when: bool) -> Self {
        Self {
            caution: Some((reason, when)),
            ..self
        }
    }
    const fn scoped(self) -> Self {
        Self {
            scoped: true,
            ..self
        }
    }
}

const AREAS: [&[Spec]; 14] = [
    devices::SETTINGS,
    touchpad::SETTINGS,
    audio::SETTINGS,
    accessibility::SETTINGS,
    effects::SETTINGS,
    look::SETTINGS,
    explorer::SETTINGS,
    system::SETTINGS,
    power::SETTINGS,
    screen::SETTINGS,
    network::SETTINGS,
    radio::SETTINGS,
    region::SETTINGS,
    apps::SETTINGS,
];

static INDEX: LazyLock<BTreeMap<&'static str, &'static Spec>> =
    LazyLock::new(|| all().map(|spec| (spec.id, spec)).collect());

pub fn all() -> impl Iterator<Item = &'static Spec> {
    AREAS.iter().flat_map(|area| area.iter())
}
pub fn find(id: &str) -> Option<&'static Spec> {
    INDEX.get(id).copied()
}

/// Inclusive bounds of a whole number, or of a position in a list of choices.
pub fn numeric_bounds(id: &str) -> Option<(u32, u32)> {
    match find(id)?.kind {
        Kind::Number(low, high) => Some((low, high)),
        Kind::Choice(labels) => Some((0, labels.len() as u32 - 1)),
        Kind::Switch | Kind::Lines => None,
    }
}
pub fn choices(id: &str) -> Option<&'static [Label]> {
    match find(id)?.kind {
        Kind::Choice(labels) => Some(labels),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate;
    use serde_json::json;

    #[test]
    fn every_setting_has_one_unambiguous_definition() {
        assert_eq!(INDEX.len(), all().count(), "duplicate identifier");
        for spec in all() {
            let id = spec.id;
            assert!(
                id.split('.').count() == 2
                    && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'),
                "{id}"
            );
            assert!(validate(id, &json!({"mode":"exec"})).is_err(), "{id}");
            assert!(validate(id, &json!("1")).is_err(), "{id}");
            assert!(validate(id, &json!(-1)).is_err(), "{id}");
            assert!(
                spec.caution.is_none() || spec.kind == Kind::Switch,
                "{id} can only warn about a switch"
            );
            match spec.kind {
                Kind::Switch => {
                    assert!(validate(id, &json!(true)).is_ok(), "{id}");
                    assert!(validate(id, &json!(0)).is_err(), "{id}");
                }
                Kind::Number(low, high) => {
                    assert!(low < high, "{id}");
                    assert!(validate(id, &json!(low)).is_ok(), "{id}");
                    assert!(validate(id, &json!(high)).is_ok(), "{id}");
                    assert!(low == 0 || validate(id, &json!(low - 1)).is_err(), "{id}");
                    assert!(validate(id, &json!(u64::from(high) + 1)).is_err(), "{id}");
                    assert!(validate(id, &json!(true)).is_err(), "{id}");
                    assert!(validate(id, &json!(0.0)).is_err(), "{id}");
                }
                Kind::Choice(labels) => {
                    assert!(labels.len() > 1, "{id}");
                    assert!(validate(id, &json!(labels.len() - 1)).is_ok(), "{id}");
                    assert!(validate(id, &json!(labels.len())).is_err(), "{id}");
                    for language in [|l: &Label| l.0, |l: &Label| l.1] {
                        let names: std::collections::BTreeSet<_> =
                            labels.iter().map(language).collect();
                        assert_eq!(names.len(), labels.len(), "{id} repeats a label");
                        assert!(names.iter().all(|s| !s.trim().is_empty()), "{id}");
                    }
                }
                Kind::Lines => assert_eq!(id, "mouse.lines"),
            }
        }
    }
}
