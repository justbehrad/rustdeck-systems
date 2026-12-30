//! Windows settings and local system information.
//!
//! Every module here owns the settings of one area and uses only interfaces Microsoft
//! documents. `adapter` maps an identifier to its module by the part before the dot.
mod account;
mod audio;
pub mod dns;
mod events;
mod explorer;
mod glass;
mod info;
mod microphone;
pub mod network;
mod power;
mod proxy;
mod radio;
mod region;
mod registry;
pub mod resources;
mod screen;
mod spi;
mod touchpad;
mod wallpaper;

pub use events::{Subscription, subscribe};
pub use glass::{glass, glass_starting};
pub use info::power;

use domain::{ObservedValue, SettingsProvider};
use serde_json::{Value, json};
use std::{
    marker::PhantomData,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{
    Win32::{
        Foundation::{E_ACCESSDENIED, E_INVALIDARG, RPC_E_CHANGED_MODE},
        Media::Audio::IMMDeviceEnumerator,
        System::WinRT::{
            RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
        },
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{Error, PCWSTR, w},
};

fn error(operation: &str, e: Error) -> String {
    format!("3: {operation} (0x{:08X})", e.code().0 as u32)
}

fn write_error(operation: &str, e: Error) -> String {
    if matches!(e.code(), E_ACCESSDENIED | E_INVALIDARG) {
        return error(operation, e);
    }
    format!(
        "5: Could not verify {operation} (0x{:08X})",
        e.code().0 as u32
    )
}

/// A value we could not restore must stay read-only, like an out of range number.
fn custom() -> String {
    "3: Windows reports a custom value that cannot be restored here. Use the Windows control panel."
        .into()
}

fn switch(value: &Value) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| "2: Expected boolean".to_string())
}

fn word(value: &Value) -> Result<u32, String> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| "2: Expected unsigned DWORD".into())
}

/// A current value. Settings of a device or a power plan also name that owner, and a level
/// keeps the exact number behind its percentage.
#[derive(Debug, Clone, PartialEq)]
struct Reading {
    value: Value,
    exact: Option<Value>,
    scope: Option<String>,
}
impl From<Value> for Reading {
    fn from(value: Value) -> Self {
        Self {
            value,
            exact: None,
            scope: None,
        }
    }
}
impl Reading {
    fn of(scope: impl Into<String>, value: Value) -> Self {
        Self {
            value,
            exact: None,
            scope: Some(scope.into()),
        }
    }
    fn raw(&self) -> Value {
        let value = self.exact.as_ref().unwrap_or(&self.value);
        match &self.scope {
            Some(scope) => json!({"scope":scope,"value":value}),
            None => value.clone(),
        }
    }
}

type Read = fn(&str) -> Result<Reading, String>;
type Write = fn(&str, &Value) -> Result<(), String>;

/// Audio output is the exception. It addresses endpoints and is handled by the provider.
fn adapter(id: &str) -> (Read, Write) {
    // The Shell owns one taskbar option. The account stores the others.
    if id == "taskbar.autoHide" {
        return (explorer::read, explorer::write);
    }
    if id.starts_with("desktop.wallpaper") || id.starts_with("desktop.slideshow") {
        return (wallpaper::read, wallpaper::write);
    }
    match id.split('.').next().unwrap_or_default() {
        "theme" | "taskbar" | "start" | "typing" | "gaming" | "autoplay" | "devices"
        | "privacy" => (account::read, account::write),
        "explorer" | "desktop" => (explorer::read, explorer::write),
        "microphone" => (microphone::read, microphone::write),
        "power" => (power::read, power::write),
        "proxy" => (proxy::read, proxy::write),
        "radio" => (radio::read, radio::write),
        "region" => (region::read, region::write),
        "screen" => (screen::read, screen::write),
        "touchpad" => (touchpad::read, touchpad::write),
        _ => (spi::read, spi::write),
    }
}

/// !Send + !Sync, since apartment initialization and cleanup must be paired
/// on the same thread, even when RoInitialize returns S_FALSE.
struct Apartment(PhantomData<Rc<()>>);
impl Apartment {
    fn new() -> Result<Self, String> {
        // SAFETY: this only initializes the calling thread. Respect an existing STA.
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED)
                .or_else(|e| {
                    if e.code() == RPC_E_CHANGED_MODE {
                        RoInitialize(RO_INIT_SINGLETHREADED)
                    } else {
                        Err(e)
                    }
                })
                .map_err(|e| error("RoInitialize", e))?;
        }
        Ok(Self(PhantomData))
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: exactly one matching successful initialization above.
        unsafe { RoUninitialize() }
    }
}

#[derive(Debug, Clone)]
pub struct Output {
    pub id: String,
    pub name: String,
    pub default: bool,
}

/// A connected microphone or other input. `None` means that Windows did not report it.
#[derive(Debug, Clone)]
pub struct Input {
    pub device: Output,
    /// Windows can use another input for calls than for everything else.
    pub calls: bool,
    pub volume: Option<u64>,
    pub mute: Option<bool>,
}

/// Create and use on the same worker. Audio service availability does not
/// gate unrelated SPI reads, display enumeration or power notifications.
pub struct WindowsProvider {
    devices: Option<IMMDeviceEnumerator>,
    _apartment: Apartment,
}

impl WindowsProvider {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            devices: None,
            _apartment: Apartment::new()?,
        })
    }

    fn devices(&mut self) -> Result<IMMDeviceEnumerator, String> {
        if let Some(en) = &self.devices {
            return Ok(en.clone());
        }
        let en = audio::enumerator()?;
        self.devices = Some(en.clone());
        Ok(en)
    }
    pub fn outputs(&mut self) -> Result<Vec<Output>, String> {
        let result = audio::outputs(&self.devices()?);
        if result.is_err() {
            self.devices = None;
        }
        result
    }

    /// Names, defaults and levels only. No input is opened for recording.
    pub fn inputs(&mut self) -> Result<Vec<Input>, String> {
        let result = audio::inputs(&self.devices()?);
        if result.is_err() {
            self.devices = None;
        }
        result
    }

    pub fn info(&mut self) -> Vec<(String, Result<String, String>)> {
        self.info_localized(false)
    }
    pub fn info_localized(&mut self, fa: bool) -> Vec<(String, Result<String, String>)> {
        info::all(fa)
    }
    /// Retry a single read-only adapter without touching other hardware.
    pub fn info_one(&mut self, key: &str, fa: bool) -> Result<String, String> {
        info::one(key, fa)
    }
}

fn is_audio(id: &str, target: &str) -> Result<bool, String> {
    if matches!(id, "audio.volume" | "audio.mute") {
        if target.is_empty()
            || target == "user"
            || target.contains('\0')
            || target.starts_with("output:")
        {
            return Err("3: Select a connected audio output".into());
        }
        Ok(true)
    } else if target == "user" {
        Ok(false)
    } else {
        Err("2: Invalid target for system parameter".into())
    }
}

impl SettingsProvider for WindowsProvider {
    fn read(&mut self, id: &str, target: &str) -> Result<ObservedValue, String> {
        let (value, raw) = if is_audio(id, target)? {
            audio::read(&audio::endpoint(&self.devices()?, target)?, id)?
        } else {
            let reading = adapter(id).0(id)?;
            let raw = reading.raw();
            (reading.value, raw)
        };
        // Windows can hold a number that is not offered here. It stays visible as custom and is
        // no mistake of the person who asked for it.
        domain::validate(id, &value).map_err(|_| custom())?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "3: System time unavailable")?
            .as_millis() as u64;
        let observation = ObservedValue {
            id: id.into(),
            target: target.into(),
            value,
            raw,
            time,
        };
        observation.check(id, target)?;
        Ok(observation)
    }
    fn validate(&mut self, id: &str, target: &str, value: &Value) -> Result<(), String> {
        domain::validate_write(id, value)?;
        is_audio(id, target)?;
        Ok(())
    }
    fn write(&mut self, id: &str, target: &str, value: &Value) -> Result<(), String> {
        domain::validate_write(id, value)?;
        if is_audio(id, target)? {
            audio::write(&audio::endpoint(&self.devices()?, target)?, id, value)
        } else {
            adapter(id).1(id, value)
        }
    }
    fn write_checked(&mut self, before: &ObservedValue, value: &Value) -> Result<(), String> {
        before.check(&before.id, &before.target)?;
        self.validate(&before.id, &before.target, value)?;
        if before.id.starts_with("power.") {
            let scope = before.raw["scope"]
                .as_str()
                .ok_or("3: Missing power plan.")?;
            return power::write_checked(&before.id, value, scope);
        }
        if let Some(scope) = before.raw["scope"].as_str() {
            let checked = match before.id.split('.').next() {
                Some("region") => region::write_checked,
                Some("radio") => radio::write_checked,
                Some("microphone") => microphone::write_checked,
                Some("proxy") => proxy::write_checked,
                Some("screen") => screen::write_checked,
                _ => return Err("3: Unknown setting owner.".into()),
            };
            return checked(&before.id, value, scope);
        }
        self.write(&before.id, &before.target, value)
    }
    fn verified(&mut self, observed: &ObservedValue, requested: &Value) -> bool {
        if observed.id == "microphone.volume" {
            return microphone::verified(&observed.raw, requested);
        }
        if observed.id != "audio.volume" {
            // Windows stores a pointer trail of 1 as 0. Both mean no trail.
            return observed.value == *requested
                || (observed.id == "mouse.trails" && observed.value == 0 && *requested == 1);
        }
        self.devices()
            .and_then(|en| audio::endpoint(&en, &observed.target))
            .is_ok_and(|ep| audio::verified(&ep, &observed.raw, requested))
    }
}

fn settings_uri(suffix: &str) -> Result<Vec<u16>, String> {
    let allowed = catalog::entries()
        .iter()
        .find(|e| e.kind == "link" && e.suffix == Some(suffix))
        .and_then(|e| e.suffix)
        .ok_or("2: Unknown Windows settings page")?;
    Ok(format!("ms-settings:{allowed}")
        .encode_utf16()
        .chain([0])
        .collect())
}

/// Success only means Windows accepted the request. Hardware and policy may
/// still redirect the user to a different page.
pub fn launch(suffix: &str) -> Result<(), String> {
    let uri = settings_uri(suffix)?;
    let _apartment = Apartment::new()?;
    // SAFETY: verb and URI are live, NUL-terminated UTF-16. The URI is built
    // exclusively from a compile-time catalog entry, never from a command line.
    let code = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(uri.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    }
    .0 as isize;
    if code <= 32 {
        return Err(format!("3: Windows Settings could not open ({code})"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{Kind, settings::Spec};

    fn accounts() -> impl Iterator<Item = &'static Spec> {
        domain::settings::all().filter(|spec| !spec.id.starts_with("audio."))
    }

    /// Different valid values. Every choice is tried, since each has its own mapping.
    fn alternatives(kind: Kind, before: &Value) -> Vec<Value> {
        match kind {
            Kind::Switch => vec![json!(before != true)],
            Kind::Lines => vec![json!({"mode":"lines","count":9}), json!({"mode":"page"})],
            Kind::Number(low, high) => [low, low + 1, low + (high - low) / 2, high]
                .into_iter()
                .take(if high > 100_000 { 2 } else { 4 })
                .map(|n| json!(n))
                .filter(|n| n != before)
                .take(2)
                .collect(),
            Kind::Choice(labels) => (0..labels.len())
                .map(|n| json!(n))
                .filter(|n| n != before)
                .collect(),
        }
    }

    /// Changes every setting of this account, one at a time, and puts it back. Requires a
    /// disposable account or VM and an explicit opt-in, so `--include-ignored` stays safe.
    #[test]
    #[ignore = "writes every setting on a disposable Windows account"]
    fn live_write_and_restore() {
        if std::env::var("RUSTDECK_DISPOSABLE_ACCOUNT").as_deref() != Ok("yes") {
            println!("Skipped. Set RUSTDECK_DISPOSABLE_ACCOUNT=yes on a disposable account.");
            return;
        }
        // Optional identifier prefixes, separated by commas.
        let only = std::env::var("RUSTDECK_ONLY").unwrap_or_default();
        let mut provider = WindowsProvider::new().unwrap();
        let (mut changed, mut refused) = (0, 0);
        let (mut skipped, mut failed) = (Vec::new(), Vec::new());
        for spec in accounts().filter(|spec| only.split(',').any(|p| spec.id.starts_with(p))) {
            let id = spec.id;
            let before = match provider.read(id, "user") {
                Ok(before) => before,
                Err(e) => {
                    println!("{id}: SKIPPED {e}");
                    skipped.push(id);
                    continue;
                }
            };
            // These can open the microphone or cut the connection. They only run by their full name.
            let named = only.split(',').any(|p| p == id);
            let sensitive = ["microphone.", "proxy.", "radio."];
            let options = if !named && sensitive.iter().any(|p| id.starts_with(p)) {
                Vec::new()
            } else if id.starts_with("power.") {
                power::test_alternatives(id, &before.value)
            } else {
                alternatives(spec.kind, &before.value)
            };
            if options.is_empty() {
                skipped.push(id);
                continue;
            }
            let mut accepted = false;
            for other in options {
                let write = provider.write_checked(&before, &other);
                let now = provider.read(id, "user");
                // Some choices are refused before anything is written, such as a calendar
                // that the current format does not offer. The control must accept another one.
                if write.as_ref().is_err_and(|e| e.starts_with("3:"))
                    && now.as_ref().is_ok_and(|now| now.unchanged(&before))
                {
                    println!("{id}: {} -> {other} refused, {write:?}", before.value);
                    refused += 1;
                    continue;
                }
                accepted = true;
                let taken =
                    write.is_ok() && now.as_ref().is_ok_and(|now| provider.verified(now, &other));
                let restore = provider.write_checked(&before, &before.original());
                let after = provider.read(id, "user");
                let restored =
                    restore.is_ok() && after.as_ref().is_ok_and(|after| after.unchanged(&before));
                if taken && restored {
                    println!("{id}: {} -> {other} -> {}", before.value, before.value);
                    changed += 1;
                } else {
                    println!(
                        "{id}: FAILED {} -> {other}: {write:?} {:?}, restored: {restore:?} {:?}",
                        before.value,
                        now.map(|o| o.value),
                        after.map(|o| o.value)
                    );
                    failed.push(id);
                    if !restored {
                        break;
                    }
                }
            }
            if !accepted {
                println!("{id}: FAILED, every change was refused");
                failed.push(id);
            }
        }
        println!(
            "{changed} changes restored, {refused} refused unchanged, {} unavailable here, {} failed",
            skipped.len(),
            failed.len()
        );
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    #[ignore = "read-only smoke test on an interactive Windows desktop"]
    fn live_reads() {
        let mut provider = WindowsProvider::new().unwrap();
        let (mut seen, mut unavailable) = (0, 0);
        let started = std::time::Instant::now();
        let mut slowest = Vec::new();
        for spec in accounts() {
            let begin = std::time::Instant::now();
            match provider.read(spec.id, "user") {
                Ok(value) => {
                    value.check(spec.id, "user").unwrap();
                    seen += 1;
                }
                // Custom values and missing features are valid on a real desktop.
                Err(e) => {
                    assert!(e.starts_with("2:") || e.starts_with("3:"), "{e}");
                    unavailable += 1;
                    println!("{}: {e}", spec.id);
                }
            }
            slowest.push((begin.elapsed(), spec.id));
        }
        println!(
            "{seen} readable, {unavailable} unavailable, {:?} in total",
            started.elapsed()
        );
        slowest.sort_unstable_by(|a, b| b.cmp(a));
        for (time, id) in slowest.iter().take(8) {
            println!("{time:?} {id}");
        }
        let outputs = provider.outputs().unwrap();
        println!("{} connected outputs", outputs.len());
        for output in outputs {
            for id in ["audio.volume", "audio.mute"] {
                let value = provider.read(id, &output.id).unwrap();
                value.check(id, &output.id).unwrap();
                assert!(provider.verified(&value, &value.raw));
                println!("{id}: OK");
            }
        }
        for (key, value) in provider.info() {
            match value {
                Ok(text) => {
                    assert!(!text.is_empty());
                    if key == "build" {
                        println!("{key}: {text}")
                    } else {
                        println!("{key}: OK")
                    }
                }
                Err(e) => println!("{key}: {e}"),
            }
        }
    }

    #[test]
    #[ignore = "uses a graphics adapter, isolated in-memory pattern only"]
    fn glass_offscreen() {
        let mut pixels = vec![0u8; 256 * 256 * 4];
        for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            pixel.copy_from_slice(&[(i % 256) as u8, (i / 256) as u8, 95, 255]);
        }
        let render = |dark| {
            rf_glass::render_offscreen(&pixels, 256, 256, (32, 32, 192, 192), 8., 1., dark).unwrap()
        };
        let dark = render(true);
        let light = render(false);
        assert_eq!(dark.len(), 192 * 192 * 4);
        assert!(dark != light);
    }

    #[test]
    fn launcher_only_allows_catalog_suffixes() {
        assert!(settings_uri("display").is_ok());
        for invalid in [
            "",
            "ms-settings:display",
            "display\0",
            "display?foo",
            "windowsupdate-action",
            "cmd.exe",
            "restart",
        ] {
            assert!(settings_uri(invalid).is_err());
        }
    }
    #[test]
    fn unresolved_output_and_wrong_targets_are_rejected() {
        for target in ["", "output:1", "user", "id\0alias"] {
            assert!(is_audio("audio.volume", target).is_err())
        }
        assert!(is_audio("mouse.speed", "output:1").is_err());
    }
}
