//! Mute and level of the default multimedia capture endpoint. No audio streams.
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
/// The endpoint control behind a setting. Outputs and inputs share the same two.
fn control(id: &str) -> Result<&'static str, String> {
    Ok(match id {
        "microphone.mute" => "audio.mute",
        "microphone.volume" => "audio.volume",
        _ => return Err("2: Unknown input setting.".into()),
    })
}
pub(super) fn read(id: &str) -> Result<Reading, String> {
    let control = control(id)?;
    let (owner, input) = current()?;
    let (value, exact) = audio::read(&input, control)?;
    Ok(Reading {
        value,
        exact: Some(exact),
        scope: Some(owner),
    })
}
pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    let control = control(id)?;
    let (owner, input) = current()?;
    if owner != scope {
        return Err("4: Default microphone changed. Review again.".into());
    }
    audio::write(&input, control, value)
}
/// A driver can round a level to its own steps. Only the device of the reading can tell.
pub(super) fn verified(raw: &Value, requested: &Value) -> bool {
    current().is_ok_and(|(owner, input)| {
        raw["scope"] == owner.as_str() && audio::verified(&input, &raw["value"], requested)
    })
}
pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("4: Review the current microphone before changing it.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_reading_shows_a_percentage_and_keeps_the_scalar() {
        let reading = Reading {
            value: json!(32),
            exact: Some(json!(0.319)),
            scope: Some("device".into()),
        };
        assert_eq!(reading.raw(), json!({"scope":"device","value":0.319}));
        for id in ["microphone.mute", "microphone.volume"] {
            assert!(write(id, &json!(true)).unwrap_err().starts_with("4:"));
        }
        assert!(control("microphone.boost").unwrap_err().starts_with("2:"));
    }
}
