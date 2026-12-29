//! Only the mute bit of the default multimedia capture endpoint. No audio streams.
//! A held COM interface prevents a concurrent device change redirecting a write.
use crate::{Reading, audio, error};
use serde_json::Value;
use windows::Win32::Media::Audio::{Endpoints::IAudioEndpointVolume, eCapture, eMultimedia};

fn current() -> Result<(String, IAudioEndpointVolume), String> {
    let devices = audio::enumerator()?;
    // SAFETY: WindowsProvider initialized COM and keeps the apartment alive.
    let device = unsafe { devices.GetDefaultAudioEndpoint(eCapture, eMultimedia) }
        .map_err(|e| error("Default microphone unavailable", e))?;
    Ok((audio::id(&device)?, audio::activate(&device)?))
}
fn check(id: &str) -> Result<(), String> {
    if id != "microphone.mute" {
        return Err("2: Unknown input setting.".into());
    }
    Ok(())
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    check(id)?;
    let (owner, input) = current()?;
    Ok(Reading::of(owner, audio::read(&input, "audio.mute")?.0))
}
pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    check(id)?;
    let (owner, input) = current()?;
    if owner != scope {
        return Err("4: Default microphone changed. Review again.".into());
    }
    audio::write(&input, "audio.mute", value)
}
pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("4: Review the current microphone before changing mute.".into())
}
