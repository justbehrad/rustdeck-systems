//! RustyFiles v1 appearance bridge. The host owns the snapshot. We only read the
//! advertised file, never private settings or assets referenced by untrusted text.
use serde_json::{Value, json};
use std::{
    env,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

const MAX_SNAPSHOT: u64 = 256 * 1024;
const THEMES: [&str; 4] = ["light", "dark", "black", "system"];
const COLORS: [&str; 15] = [
    "window",
    "sidebar",
    "content",
    "card",
    "text",
    "text_secondary",
    "text_tertiary",
    "border",
    "divider",
    "accent",
    "accent_text",
    "hover",
    "pressed",
    "selection",
    "danger",
];
const GLASS: [&str; 5] = ["frost", "tint", "refraction", "saturation", "surface"];

fn installed_path(exe: &Path) -> Option<PathBuf> {
    let version = exe.parent()?;
    let addon = version.parent()?;
    if !exe.file_name()?.eq_ignore_ascii_case("rustdeck.exe")
        || !addon.file_name()?.eq_ignore_ascii_case("rustdeck")
    {
        return None;
    }
    let folder = version.file_name()?.to_str()?;
    let numeric = folder.trim_start_matches('v').split(['+', '-']).next()?;
    if numeric.split('.').count() != 3 || !numeric.split('.').all(|n| n.parse::<u32>().is_ok()) {
        return None;
    }
    Some(addon.parent()?.join("look.json"))
}

pub fn path() -> Option<PathBuf> {
    env::var_os("RUSTYFILES_LOOK")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| installed_path(&env::current_exe().ok()?))
}

fn arg(name: &str, args: impl Iterator<Item = String>) -> Option<String> {
    let mut args = args;
    while let Some(a) = args.next() {
        if a == name {
            return args.next();
        }
        if let Some(value) = a.strip_prefix(name).and_then(|s| s.strip_prefix('=')) {
            return Some(value.to_owned());
        }
    }
    None
}

fn preference(name: &str) -> String {
    let value = arg(
        name,
        env::args_os().skip(1).filter_map(|s| s.into_string().ok()),
    )
    .unwrap_or_default()
    .to_ascii_lowercase();
    match name {
        "--theme" if THEMES.contains(&value.as_str()) => value,
        "--lang" if value != "system" => lang(&value).unwrap_or("system").into(),
        _ => "system".into(),
    }
}

pub fn theme() -> String {
    preference("--theme")
}
pub fn language() -> String {
    preference("--lang")
}

fn lang(code: &str) -> Option<&'static str> {
    if code.len() > 40
        || !code
            .split(['-', '_'])
            .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric()))
    {
        return None;
    }
    let first = code.split(['-', '_']).next()?;
    if !first.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(if first.eq_ignore_ascii_case("fa") {
        "fa"
    } else {
        "en"
    })
}

fn color(v: &Value) -> Result<&str, String> {
    v.as_str()
        .filter(|s| {
            matches!(s.len(), 7 | 9)
                && s.starts_with('#')
                && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
        })
        .ok_or_else(|| "Invalid appearance color.".into())
}
fn snapshot(v: Value) -> Result<Value, String> {
    if v["version"].as_u64() != Some(1) {
        return Err("Unsupported appearance version.".into());
    }
    let theme = v["theme"]
        .as_str()
        .filter(|s| THEMES[..3].contains(s))
        .ok_or("Unknown resolved theme.")?;
    let setting = v["theme_setting"]
        .as_str()
        .filter(|s| THEMES.contains(s))
        .ok_or("Invalid theme preference.")?;
    let language = v["language"]
        .as_str()
        .and_then(lang)
        .ok_or("Invalid language.")?;
    let font = v["font"]
        .as_str()
        .map(str::trim)
        .filter(|s| {
            s.len() <= 256
                && !s
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '/' | '\\' | '#' | ':' | ','))
        })
        .ok_or("Expected a font family name.")?;
    let percent = v["text_percent"]
        .as_u64()
        .filter(|n| (75..=125).contains(n))
        .ok_or("Invalid appearance scale.")?;
    let mut material = v["material"]
        .as_str()
        .filter(|s| matches!(*s, "mica" | "mica_alt" | "acrylic" | "solid" | "glass"))
        .ok_or("Invalid backdrop.")?;
    if theme == "black" {
        material = "solid"
    }
    let mut glass = Value::Null;
    if material == "glass" {
        for field in GLASS {
            glass[field] = v["glass"][field]
                .as_u64()
                .filter(|n| *n <= 100)
                .ok_or("Invalid glass setting.")?
                .into();
        }
    }
    let mut colors = json!({});
    for field in COLORS {
        colors[field] = color(&v["colors"][field])?.into();
    }
    let accent = color(&v["accent"])?;
    if !accent.eq_ignore_ascii_case(color(&colors["accent"])?) {
        return Err("Inconsistent appearance accent.".into());
    }
    Ok(json!({
        "version":1,"theme":theme,"theme_setting":setting,"language":language,"accent":accent,
        "font":font,"text_percent":percent,"material":material,"glass":glass,"colors":colors
    }))
}

/// Reopen by name after replacement. A failed parse must leave the caller's last
/// valid snapshot intact. Unknown v1 extensions are dropped from the returned object.
pub fn load(path: &Path) -> Result<Value, String> {
    let file = File::open(path).map_err(|_| "Appearance file unavailable.")?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("Expected an appearance file.".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_SNAPSHOT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read the appearance file.")?;
    if bytes.len() as u64 > MAX_SNAPSHOT {
        return Err("Appearance file is too large.".into());
    }
    snapshot(serde_json::from_slice(&bytes).map_err(|_| "Incomplete appearance file.")?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Value {
        let mut v = json!({"version":1,"theme":"dark","theme_setting":"system","language":"fa-IR",
            "accent":"#ABcdef","font":"Segoe UI Variable","text_percent":112,"material":"glass",
            "glass":{"frost":0,"tint":100,"saturation":40,"refraction":80,"surface":50},
            "colors":{"extension":"ignored"},"extension":42});
        for name in COLORS {
            v["colors"][name] = json!("#FFFF00AE")
        }
        v["colors"]["accent"] = json!("#ABCDEF");
        v
    }

    #[test]
    fn only_uses_install_layout_for_direct_launch() {
        assert_eq!(
            installed_path(Path::new("root/rustdeck/0.1.0/rustdeck.exe")),
            Some(PathBuf::from("root/look.json"))
        );
        assert!(installed_path(Path::new("root/other/0.1.0/rustdeck.exe")).is_none());
        assert!(installed_path(Path::new("root/rustdeck/debug/rustdeck.exe")).is_none());
        assert_eq!(
            arg(
                "--lang",
                ["--ignored", "--lang=fa"].map(String::from).into_iter()
            )
            .as_deref(),
            Some("fa")
        );
        assert_eq!(
            arg(
                "--theme",
                ["--theme", "light"].map(String::from).into_iter()
            )
            .as_deref(),
            Some("light")
        );
    }
    #[test]
    fn preserves_alpha_last_and_handles_fallbacks() {
        let mut v = snapshot(sample()).unwrap();
        assert_eq!(v["colors"]["window"], "#FFFF00AE");
        assert_eq!(v["language"], "fa");
        assert!(v.get("extension").is_none());
        assert!(v["colors"].get("extension").is_none());
        v["theme"] = json!("black");
        v["language"] = json!("fr-FR");
        let v = snapshot(v).unwrap();
        assert_eq!(v["material"], "solid");
        assert_eq!(v["language"], "en");
        assert!(v["glass"].is_null());
    }
    #[test]
    fn rejects_partial_or_invalid_values() {
        for (pointer, value) in [
            ("/version", json!(2)),
            ("/font", json!("file:///local.ttf")),
            ("/glass/tint", json!(101)),
            ("/colors/hover", json!("#12345g")),
            ("/text_percent", json!(0)),
            ("/colors/text", Value::Null),
        ] {
            let mut v = sample();
            *v.pointer_mut(pointer).unwrap() = value;
            assert!(snapshot(v).is_err());
        }
    }
}
