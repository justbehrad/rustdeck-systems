//! Windows settings and local system information. No registry writes.
mod audio;
mod events;
mod glass;
mod info;
pub mod network;
mod power;
pub mod resources;
mod spi;

pub use events::{Subscription, subscribe};
pub use glass::{glass, glass_starting};
pub use info::power;

use domain::{ObservedValue, SettingsProvider};
use serde_json::Value;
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
        } else if domain::is_power(id) {
            power::read(id)?
        } else {
            let value = spi::read(id)?;
            (value.clone(), value)
        };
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
        } else if domain::is_power(id) {
            power::write(id, value)
        } else {
            spi::write(id, value)
        }
    }
    fn verified(&mut self, observed: &ObservedValue, requested: &Value) -> bool {
        if observed.id != "audio.volume" {
            return observed.value == *requested;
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
    #[test]
    #[ignore = "read-only smoke test on an interactive Windows desktop"]
    fn live_reads() {
        let mut provider = WindowsProvider::new().unwrap();
        let (mut seen, mut unavailable) = (0, 0);
        for entry in catalog::entries()
            .iter()
            .filter(|e| e.kind == "direct" && !e.id.starts_with("audio."))
        {
            match provider.read(entry.id, "user") {
                Ok(value) => {
                    value.check(entry.id, "user").unwrap();
                    seen += 1;
                    println!("{}: OK", entry.id);
                }
                // Custom values and missing features are valid on a real desktop.
                Err(e) => {
                    assert!(e.starts_with("2:") || e.starts_with("3:"), "{e}");
                    unavailable += 1;
                    println!("{}: {e}", entry.id);
                }
            }
        }
        println!("{seen} readable, {unavailable} unavailable");
        assert_eq!(seen + unavailable, 88);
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
