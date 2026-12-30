//! Pure models and policies shared by desktop, console, and the platform adapter.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub mod settings;
pub use settings::{Caution, Kind, choices, numeric_bounds};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub id: String,
    pub target: String,
    pub value: Value,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub settings: Vec<Setting>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObservedValue {
    pub id: String,
    pub target: String,
    pub value: Value,
    pub raw: Value,
    /// Observation time, milliseconds since the Unix epoch.
    pub time: u64,
}
impl ObservedValue {
    pub fn same_key(&self, other: &Self) -> bool {
        self.id == other.id && self.target == other.target
    }

    /// The timestamp is metadata. Never use rounded display values for conflict checks.
    pub fn unchanged(&self, other: &Self) -> bool {
        self.same_key(other) && self.raw == other.raw && self.value == other.value
    }
    /// The exact level behind a volume percentage. An input also names its device.
    fn level(&self) -> Option<&Value> {
        match self.id.as_str() {
            "audio.volume" => Some(&self.raw),
            "microphone.volume" => Some(&self.raw["value"]),
            _ => None,
        }
    }
    /// The value to request when restoring this reading. A volume keeps its exact scalar.
    pub fn original(&self) -> Value {
        self.level().unwrap_or(&self.value).clone()
    }
    pub fn check(&self, id: &str, target: &str) -> Result<(), String> {
        if self.id != id || self.target != target {
            return Err("4: The observed target changed. Refresh and review again.".into());
        }
        validate(id, &self.value)?;
        let level = self.level();
        if level.is_some_and(|level| !is_scalar(level)) {
            return Err("3: Missing raw audio reading.".into());
        }
        if settings::find(id).is_some_and(|spec| spec.scoped) {
            // A power plan or device owns the value. Switching it is a conflict.
            let scope = self.raw["scope"].as_str().unwrap_or_default();
            if scope.is_empty() || level.is_none() && self.raw["value"] != self.value {
                return Err("3: The reading does not name its owner.".into());
            }
        } else if level.is_none() && self.raw != self.value {
            return Err("3: Inconsistent setting reading.".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DraftChange {
    pub before: ObservedValue,
    pub value: Value,
}
impl DraftChange {
    pub fn is_noop(&self) -> bool {
        match self.before.level() {
            Some(level) if self.value.is_f64() => self.value == *level,
            _ => self.value == self.before.value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub time: u64,
    pub source: String,
    pub profile: Option<String>,
    pub undo_of: Option<String>,
    pub items: Vec<RunItem>,
    pub status: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunItem {
    pub before: ObservedValue,
    pub requested: Value,
    pub verified: Option<ObservedValue>,
    pub status: String,
    pub error: Option<String>,
}
impl Run {
    pub fn finish(&mut self) {
        let count = self
            .items
            .iter()
            .filter(|item| item.status == "verified")
            .count();
        self.status = if count > 0 && count == self.items.len() {
            "verified"
        } else if count > 0 {
            "partial"
        } else if self.items.iter().any(|i| i.status == "uncertain") {
            "uncertain"
        } else {
            "failed"
        }
        .into();
    }
}

pub trait SettingsProvider {
    fn read(&mut self, id: &str, target: &str) -> Result<ObservedValue, String>;
    fn write(&mut self, id: &str, target: &str, value: &Value) -> Result<(), String>;
    /// A scoped adapter must bind the write to the owner shown at review time.
    fn write_checked(&mut self, before: &ObservedValue, value: &Value) -> Result<(), String> {
        self.write(&before.id, &before.target, value)
    }
    fn validate(&mut self, id: &str, _target: &str, value: &Value) -> Result<(), String> {
        validate_write(id, value)
    }
    /// Providers may use documented device-specific quantization for volume.
    fn verified(&mut self, observed: &ObservedValue, requested: &Value) -> bool {
        observed.value == *requested || (requested.is_f64() && observed.level() == Some(requested))
    }
}

/// Portable volumes are integral percentages. Floating point scalars are confined to undo.
pub fn validate(id: &str, value: &Value) -> Result<(), String> {
    let whole = |low: u32, high: u32| {
        value
            .as_u64()
            .is_some_and(|n| (u64::from(low)..=u64::from(high)).contains(&n))
    };
    let good = match settings::find(id).ok_or("2: Unknown setting.")?.kind {
        Kind::Switch => value.is_boolean(),
        Kind::Number(low, high) => whole(low, high),
        Kind::Choice(labels) => whole(0, labels.len() as u32 - 1),
        Kind::Lines => {
            value
                .as_object()
                .is_some_and(|map| match map.get("mode").and_then(Value::as_str) {
                    Some("page") => map.len() == 1,
                    Some("lines") => {
                        map.len() == 2
                            && map
                                .get("count")
                                .and_then(Value::as_u64)
                                .is_some_and(|v| v < u64::from(u32::MAX))
                    }
                    _ => false,
                })
        }
    };
    if good {
        Ok(())
    } else {
        Err(format!("2: Invalid value for {id}."))
    }
}

/// Settings that Windows keeps as an exact scalar and people see as a percentage.
fn is_level(id: &str) -> bool {
    matches!(id, "audio.volume" | "microphone.volume")
}
fn is_scalar(value: &Value) -> bool {
    value.is_f64() && value.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x))
}

pub fn validate_write(id: &str, value: &Value) -> Result<(), String> {
    if is_level(id) && is_scalar(value) {
        return Ok(());
    }
    validate(id, value)
}

pub fn display_value(id: &str, value: &Value) -> Value {
    if is_level(id) && value.is_f64() {
        json!((value.as_f64().unwrap_or_default() * 100.0).round() as u32)
    } else {
        value.clone()
    }
}

pub fn needs_confirmation(change: &DraftChange) -> bool {
    match change.before.id.as_str() {
        "audio.mute" => change.value == false && change.before.value != false,
        "audio.volume" => change.value.as_f64().is_some_and(|x| {
            let scalar = if change.value.is_f64() { x } else { x / 100.0 };
            scalar > change.before.raw.as_f64().unwrap_or_default()
        }),
        _ => caution(change).is_some(),
    }
}

/// Why this change needs an acknowledgement of its own, unless it is about loudness.
pub fn caution(change: &DraftChange) -> Option<Caution> {
    let (reason, when) = settings::find(&change.before.id)?.caution?;
    if matches!(reason, Caution::Proxy | Caution::Connection) {
        return (change.value != change.before.value).then_some(reason);
    }
    (change.value == when && change.before.value != when).then_some(reason)
}

/// Sort key ensures mute, then volume, then unmute on every endpoint. The two battery
/// levels move apart before they move closer, so the critical one never passes the low one
/// on the way. A new power plan comes after the changes reviewed for the present plan.
pub fn order(change: &DraftChange) -> (u8, &str, &str) {
    let id = change.before.id.as_str();
    let raised = change.value.as_u64() > change.before.value.as_u64();
    let priority = match id {
        "audio.mute" | "microphone.mute" if change.value == true => 0,
        "audio.volume" | "microphone.volume" => 1,
        "power.criticalLevelBattery" if raised => 3,
        "power.lowLevelBattery" if !raised => 3,
        "audio.mute" | "microphone.mute" => 4,
        "power.plan" => 5,
        _ => 2,
    };
    (priority, id, &change.before.target)
}

pub fn normalize(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ك' => 'ک',
            'ي' | 'ى' => 'ی',
            '\u{200c}' | '\u{200d}' => ' ',
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            _ => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn is_portable(target: &str) -> bool {
    target
        .strip_prefix("output:")
        .is_some_and(|s| s.parse::<u32>().is_ok_and(|n| n > 0 && n.to_string() == s))
}

pub fn validate_target(id: &str, target: &str, portable_only: bool) -> Result<(), String> {
    if id.starts_with("audio.") {
        if is_portable(target)
            || (!portable_only
                && !target.trim().is_empty()
                && target != "user"
                && !target.starts_with("output:")
                && !target.chars().any(char::is_control))
        {
            return Ok(());
        }
    } else if target == "user" {
        return Ok(());
    }
    Err("2: Invalid setting target.".into())
}

pub fn validate_profile(profile: &Profile, portable_only: bool) -> Result<(), String> {
    if profile.name.chars().any(char::is_control) || normalize(&profile.name).is_empty() {
        return Err("2: Enter a valid profile name.".into());
    }
    let mut keys = BTreeSet::new();
    for setting in &profile.settings {
        validate(&setting.id, &setting.value)?;
        validate_target(&setting.id, &setting.target, portable_only)?;
        if !keys.insert((&setting.id, &setting.target)) {
            return Err("2: Duplicate setting and target.".into());
        }
    }
    Ok(())
}

/// Preserve the original baseline even when a profile replaces a proposed value.
pub fn merge_drafts(
    current: &[DraftChange],
    additions: &[DraftChange],
    use_new: bool,
) -> Vec<DraftChange> {
    let mut result = current.to_vec();
    for add in additions {
        if let Some(i) = result.iter().position(|x| x.before.same_key(&add.before)) {
            if !use_new {
                continue;
            }
            result[i].value = add.value.clone();
            if result[i].is_noop() {
                result.remove(i);
            }
        } else if !add.is_noop() {
            result.push(add.clone());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_owner_is_a_conflict_even_at_the_same_value() {
        let on = |plan: &str| ObservedValue {
            id: "power.sleepPlugged".into(),
            target: "user".into(),
            value: json!(900),
            raw: json!({"scope":plan,"value":900}),
            time: 1,
        };
        assert!(on("a").check("power.sleepPlugged", "user").is_ok());
        assert!(on("").check("power.sleepPlugged", "user").is_err());
        assert!(on("a").unchanged(&on("a")));
        assert!(!on("a").unchanged(&on("b")));
        assert_eq!(on("a").original(), json!(900));
        let mut stale = on("a");
        stale.raw["value"] = json!(60);
        assert!(stale.check("power.sleepPlugged", "user").is_err());
        stale.raw = json!(900);
        assert!(stale.check("power.sleepPlugged", "user").is_err());
    }
    #[test]
    fn battery_levels_move_apart_first_and_a_new_plan_comes_last() {
        let (critical, low) = ("power.criticalLevelBattery", "power.lowLevelBattery");
        let change = |id: &str, from: u32, to: u32| DraftChange {
            before: ObservedValue {
                id: id.into(),
                target: "user".into(),
                value: json!(from),
                raw: json!({"scope":"plan","value":from}),
                time: 1,
            },
            value: json!(to),
        };
        for ((from, to), (low_from, low_to)) in [((5, 15), (10, 20)), ((15, 5), (20, 10))] {
            let mut changes = [
                change("power.plan", 1, 2),
                change(critical, from, to),
                change(low, low_from, low_to),
                change("power.wakeTimersPlugged", 0, 1),
            ];
            changes.sort_by(|a, b| order(a).cmp(&order(b)));
            assert_eq!(changes[3].before.id, "power.plan");
            let (mut now_critical, mut now_low) = (from, low_from);
            for step in &changes {
                match step.before.id.as_str() {
                    id if id == critical => now_critical = to,
                    id if id == low => now_low = low_to,
                    _ => {}
                }
                assert!(now_critical <= now_low);
            }
        }
    }
    #[test]
    fn special_scroll_values() {
        for value in [
            json!({"mode":"lines","count":0}),
            json!({"mode":"lines","count":4294967294u32}),
            json!({"mode":"page"}),
        ] {
            assert!(validate("mouse.lines", &value).is_ok())
        }
        for value in [
            json!({"mode":"lines","count":4294967295u32}),
            json!({"mode":"page","count":0}),
            json!({"mode":"lines","count":-1}),
            json!({"mode":"lines","count":5,"exec":"bad"}),
        ] {
            assert!(validate("mouse.lines", &value).is_err())
        }
        assert!(validate_write("audio.volume", &json!(0.5)).is_ok());
        assert!(validate("audio.volume", &json!(0.5)).is_err());
        assert!(validate_write("audio.volume", &json!(1.3)).is_err());
    }
    #[test]
    fn an_input_level_keeps_its_scalar_and_its_device() {
        let id = "microphone.volume";
        let mut before = ObservedValue {
            id: id.into(),
            target: "user".into(),
            value: json!(32),
            raw: json!({"scope":"device","value":0.319}),
            time: 1,
        };
        assert_eq!(before.check(id, "user"), Ok(()));
        assert_eq!(before.original(), json!(0.319));
        assert!(
            validate_write(id, &before.original()).is_ok() && validate(id, &json!(0.3)).is_err()
        );
        assert_eq!(display_value(id, &json!(0.319)), json!(32));
        let change = |value| DraftChange {
            before: before.clone(),
            value,
        };
        assert!(change(json!(32)).is_noop() && change(json!(0.319)).is_noop());
        assert!(!change(json!(0.32)).is_noop() && !change(json!(33)).is_noop());
        assert!(!needs_confirmation(&change(json!(90))));
        // The rounded percentage alone could not restore the device.
        before.raw["value"] = json!(32);
        assert!(before.check(id, "user").is_err());
        before.raw = json!({"value":0.319});
        assert!(before.check(id, "user").is_err());
    }
    #[test]
    fn normalized_names_and_target_ids() {
        assert_eq!(normalize("  كي‌برد   ١۲3 "), normalize("کی برد 123"));
        assert_eq!(normalize(" PRESENTATION "), "presentation");
        for bad in [
            "output:0",
            "output:01",
            "output:+1",
            "output:A",
            "user",
            "C:/",
        ] {
            assert!(!is_portable(bad))
        }
        assert!(is_portable("output:12"));
    }
    #[test]
    fn merge_keeps_baseline_and_removes_noop() {
        let before = ObservedValue {
            id: "mouse.speed".into(),
            target: "user".into(),
            value: json!(10),
            raw: json!(10),
            time: 1,
        };
        let current = [DraftChange {
            before: before.clone(),
            value: json!(7),
        }];
        let mut next = DraftChange {
            before,
            value: json!(4),
        };
        next.before.time = 3;
        assert_eq!(merge_drafts(&current, &[next.clone()], false), current);
        let merged = merge_drafts(&current, &[next.clone()], true);
        assert_eq!(merged[0].before.time, 1);
        assert_eq!(merged[0].value, 4);
        next.value = json!(10);
        assert!(merge_drafts(&current, &[next], true).is_empty());
    }
}
