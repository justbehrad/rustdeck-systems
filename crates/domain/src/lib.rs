//! Pure models and policies shared by desktop, console, and the platform adapter.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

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
    pub fn check(&self, id: &str, target: &str) -> Result<(), String> {
        if self.id != id || self.target != target {
            return Err("4: The observed target changed. Refresh and review again.".into());
        }
        validate(id, &self.value)?;
        if id == "audio.volume" {
            if !self.raw.is_f64() || !self.raw.as_f64().is_some_and(|v| (0.0..=1.0).contains(&v)) {
                return Err("3: Missing raw audio reading.".into());
            }
        } else if is_power(id) {
            // The raw reading names the power plan, so a plan switch is a conflict.
            let plan = self.raw["plan"].as_str().unwrap_or_default();
            if plan.is_empty() || self.raw["seconds"] != self.value {
                return Err("3: Missing power plan reading.".into());
            }
        } else if self.raw != self.value {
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
        if self.before.id == "audio.volume" && self.value.is_f64() {
            self.value == self.before.raw
        } else {
            self.value == self.before.value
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
    fn validate(&mut self, id: &str, _target: &str, value: &Value) -> Result<(), String> {
        validate_write(id, value)
    }
    /// Providers may use documented device-specific quantization for volume.
    fn verified(&mut self, observed: &ObservedValue, requested: &Value) -> bool {
        observed.value == *requested
            || (observed.id == "audio.volume" && requested.is_f64() && observed.raw == *requested)
    }
}

/// Editable numeric intervals, including both endpoints. New desktop controls use
/// intentionally conservative ranges. A custom value outside them is rejected at
/// read time to avoid overwriting a setting that we could not later restore.
pub fn numeric_bounds(id: &str) -> Option<(u32, u32)> {
    Some(match id {
        "mouse.speed" => (1, 20),
        "mouse.doubleClickTime" => (100, 5000),
        "mouse.trails" => (0, 7),
        "display.clearTypeContrast" => (1000, 2200),
        "system.hoverDelay" => (0, 5000),
        "system.flashCount" => (1, 10),
        "mouse.chars" => (0, u32::MAX),
        "keyboard.delay" => (0, 3),
        "keyboard.rate" => (0, 31),
        "audio.volume" => (0, 100),
        "mouse.hoverTime" => (10, 5000),
        "mouse.hoverWidth" => (1, 128),
        "mouse.hoverHeight" => (1, 128),
        "accessibility.focusWidth" => (1, 20),
        "accessibility.focusHeight" => (1, 20),
        "accessibility.messageDuration" => (5, 300),
        "effects.menuDelay" => (0, 5000),
        "accessibility.caretWidth" => (1, 20),
        "mouse.clickLockTime" => (200, 2200),
        "mouse.doubleClickWidth" => (1, 128),
        "mouse.doubleClickHeight" => (1, 128),
        "mouse.dragWidth" => (1, 128),
        "mouse.dragHeight" => (1, 128),
        "system.screenSaverDelay" => (0, 599_940),
        "accessibility.mouseKeysSpeed" => (10, 360),
        "accessibility.mouseKeysRamp" => (1000, 5000),
        "accessibility.touchFeedback" => (0, 2),
        "power.screenOffPlugged" => (0, 86_400),
        "power.screenOffBattery" => (0, 86_400),
        "power.sleepPlugged" => (0, 86_400),
        "power.sleepBattery" => (0, 86_400),
        _ => return None,
    })
}

/// Timeouts that belong to the active power plan rather than to the account.
pub fn is_power(id: &str) -> bool {
    id.starts_with("power.")
}

/// Portable volumes are integral percentages. Floating point scalars are confined to undo.
pub fn validate(id: &str, value: &Value) -> Result<(), String> {
    let good = match id {
        "mouse.lines" => {
            value
                .as_object()
                .is_some_and(|map| match map.get("mode").and_then(Value::as_str) {
                    Some("page") => map.len() == 1,
                    Some("lines") => {
                        map.len() == 2
                            && map
                                .get("count")
                                .and_then(Value::as_u64)
                                .is_some_and(|v| v < u32::MAX as u64)
                    }
                    _ => false,
                })
        }
        "audio.mute"
        | "mouse.hideTyping"
        | "mouse.locate"
        | "keyboard.cues"
        | "mouse.snap"
        | "mouse.clickLock"
        | "mouse.shadow"
        | "keyboard.preference"
        | "accessibility.animations"
        | "accessibility.showSounds"
        | "effects.comboAnimation"
        | "effects.smoothLists"
        | "effects.menuAnimation"
        | "effects.menuFade"
        | "effects.selectionFade"
        | "effects.tooltipAnimation"
        | "effects.tooltipFade"
        | "effects.dropShadow"
        | "system.beep"
        | "display.smoothing"
        | "system.arrange"
        | "system.dock"
        | "system.dragRestore"
        | "system.snapSize"
        | "system.dragContent"
        | "system.hoverActivate"
        | "system.hoverRaise"
        | "effects.windowAnimation"
        | "effects.iconWrap"
        | "effects.flatMenus"
        | "effects.rightMenus"
        | "effects.hotTracking"
        | "effects.gradientTitles"
        | "mouse.precision"
        | "mouse.swapButtons"
        | "mouse.hoverScroll"
        | "accessibility.stickyKeys"
        | "accessibility.stickyShortcut"
        | "accessibility.toggleKeys"
        | "accessibility.toggleShortcut"
        | "accessibility.filterKeys"
        | "accessibility.filterShortcut"
        | "accessibility.mouseKeys"
        | "accessibility.mouseKeysShortcut"
        | "accessibility.hideBackgrounds"
        | "accessibility.audioDescription"
        | "display.clearType"
        | "display.subpixelRgb"
        | "accessibility.stickySound"
        | "accessibility.stickyLock"
        | "accessibility.stickyTwoKeysOff"
        | "accessibility.stickyShortcutSound"
        | "accessibility.toggleShortcutSound"
        | "accessibility.filterClick"
        | "accessibility.filterShortcutSound"
        | "accessibility.mouseKeysShortcutSound"
        | "accessibility.mouseKeysModifiers"
        | "accessibility.mouseKeysNumLock" => value.is_boolean(),
        _ => {
            let (lo, hi) = numeric_bounds(id).ok_or("2: Unknown setting.")?;
            value
                .as_u64()
                .is_some_and(|n| (u64::from(lo)..=u64::from(hi)).contains(&n))
        }
    };
    if good {
        Ok(())
    } else {
        Err(format!("2: Invalid value for {id}."))
    }
}

pub fn validate_write(id: &str, value: &Value) -> Result<(), String> {
    if id == "audio.volume"
        && value.is_f64()
        && value.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x))
    {
        return Ok(());
    }
    validate(id, value)
}

pub fn display_value(id: &str, value: &Value) -> Value {
    if id == "audio.volume" && value.is_f64() {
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
        _ => affects_input(change),
    }
}

/// Switching these on can make typing or clicking seem broken, RustDeck included.
/// Filter keys ignores short key presses.
pub fn affects_input(change: &DraftChange) -> bool {
    matches!(
        change.before.id.as_str(),
        "accessibility.filterKeys" | "mouse.swapButtons"
    ) && change.value == true
        && change.before.value != true
}

/// Sort key ensures mute, then volume, then unmute on every endpoint.
pub fn order(change: &DraftChange) -> (u8, &str, &str) {
    let priority = match change.before.id.as_str() {
        "audio.mute" if change.value == true => 0,
        "audio.volume" => 1,
        "audio.mute" => 3,
        _ => 2,
    };
    (priority, &change.before.id, &change.before.target)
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
    fn a_power_plan_switch_is_a_conflict_even_at_the_same_timeout() {
        let on = |plan: &str| ObservedValue {
            id: "power.sleepPlugged".into(),
            target: "user".into(),
            value: json!(900),
            raw: json!({"plan":plan,"seconds":900}),
            time: 1,
        };
        assert!(on("a").check("power.sleepPlugged", "user").is_ok());
        assert!(on("").check("power.sleepPlugged", "user").is_err());
        assert!(on("a").unchanged(&on("a")));
        assert!(!on("a").unchanged(&on("b")));
        let mut stale = on("a");
        stale.raw["seconds"] = json!(60);
        assert!(stale.check("power.sleepPlugged", "user").is_err());
        stale.raw = json!(900);
        assert!(stale.check("power.sleepPlugged", "user").is_err());
    }
    #[test]
    fn exact_domains_and_special_scroll_values() {
        for (id, lo, hi) in [
            ("mouse.hoverTime", 10, 5000),
            ("mouse.hoverWidth", 1, 128),
            ("mouse.hoverHeight", 1, 128),
            ("accessibility.focusWidth", 1, 20),
            ("accessibility.focusHeight", 1, 20),
            ("accessibility.messageDuration", 5, 300),
            ("effects.menuDelay", 0, 5000),
            ("accessibility.caretWidth", 1, 20),
            ("mouse.clickLockTime", 200, 2200),
            ("mouse.doubleClickWidth", 1, 128),
            ("mouse.doubleClickHeight", 1, 128),
            ("mouse.dragWidth", 1, 128),
            ("mouse.dragHeight", 1, 128),
            ("system.screenSaverDelay", 0, 599_940),
            ("accessibility.mouseKeysSpeed", 10, 360),
            ("accessibility.mouseKeysRamp", 1000, 5000),
            ("accessibility.touchFeedback", 0, 2),
            ("power.screenOffPlugged", 0, 86_400),
            ("power.screenOffBattery", 0, 86_400),
            ("power.sleepPlugged", 0, 86_400),
            ("power.sleepBattery", 0, 86_400),
            ("mouse.speed", 1, 20),
            ("mouse.doubleClickTime", 100, 5000),
            ("mouse.trails", 0, 7),
            ("display.clearTypeContrast", 1000, 2200),
            ("system.hoverDelay", 0, 5000),
            ("system.flashCount", 1, 10),
            ("keyboard.delay", 0, 3),
            ("keyboard.rate", 0, 31),
            ("audio.volume", 0, 100),
            ("mouse.chars", 0, u32::MAX as i64),
        ] {
            for n in [lo, hi] {
                assert!(validate(id, &json!(n)).is_ok())
            }
            for n in [
                json!(lo - 1),
                json!(hi + 1),
                json!(0.0),
                json!(false),
                json!("3"),
            ] {
                assert!(validate(id, &n).is_err())
            }
        }
        for id in [
            "mouse.snap",
            "mouse.clickLock",
            "mouse.shadow",
            "keyboard.preference",
            "accessibility.animations",
            "accessibility.showSounds",
            "effects.comboAnimation",
            "effects.smoothLists",
            "effects.menuAnimation",
            "effects.menuFade",
            "effects.selectionFade",
            "effects.tooltipAnimation",
            "effects.tooltipFade",
            "effects.dropShadow",
            "system.beep",
            "display.smoothing",
            "system.arrange",
            "system.dock",
            "system.dragRestore",
            "system.snapSize",
            "system.dragContent",
            "system.hoverActivate",
            "system.hoverRaise",
            "effects.windowAnimation",
            "effects.iconWrap",
            "effects.flatMenus",
            "effects.rightMenus",
            "effects.hotTracking",
            "effects.gradientTitles",
            "mouse.precision",
            "mouse.swapButtons",
            "mouse.hoverScroll",
            "accessibility.stickyKeys",
            "accessibility.stickyShortcut",
            "accessibility.toggleKeys",
            "accessibility.toggleShortcut",
            "accessibility.filterKeys",
            "accessibility.filterShortcut",
            "accessibility.mouseKeys",
            "accessibility.mouseKeysShortcut",
            "accessibility.hideBackgrounds",
            "accessibility.audioDescription",
            "display.clearType",
            "display.subpixelRgb",
            "accessibility.stickySound",
            "accessibility.stickyLock",
            "accessibility.stickyTwoKeysOff",
            "accessibility.stickyShortcutSound",
            "accessibility.toggleShortcutSound",
            "accessibility.filterClick",
            "accessibility.filterShortcutSound",
            "accessibility.mouseKeysShortcutSound",
            "accessibility.mouseKeysModifiers",
            "accessibility.mouseKeysNumLock",
            "keyboard.cues",
            "mouse.locate",
            "mouse.hideTyping",
            "audio.mute",
        ] {
            assert!(validate(id, &json!(true)).is_ok());
            assert!(validate(id, &json!(0)).is_err());
        }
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
