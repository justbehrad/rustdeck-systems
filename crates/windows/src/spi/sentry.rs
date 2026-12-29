//! Visual signals for sounds. SOUNDSENTRY contains a pointer, so it has its own exchange.
//! <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-soundsentryw>
use crate::{custom, error, switch, word, write_error};
use serde_json::{Value, json};
use windows::Win32::UI::{Accessibility::*, WindowsAndMessaging::*};

#[derive(Clone, Copy)]
pub(super) enum Part {
    On,
    Style,
}

fn load() -> Result<SOUNDSENTRYW, String> {
    let mut state = SOUNDSENTRYW {
        cbSize: size_of::<SOUNDSENTRYW>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure is initialized, writable and announces its size twice.
    unsafe {
        SystemParametersInfoW(
            SPI_GETSOUNDSENTRY,
            state.cbSize,
            Some((&raw mut state).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| error("SPI_GETSOUNDSENTRY", e))?;
    if state.dwFlags.0 & SSF_AVAILABLE.0 == 0 {
        return Err("3: Windows marks visual alerts for sounds as unavailable.".into());
    }
    Ok(state)
}

fn get(state: &SOUNDSENTRYW, part: Part) -> Result<Value, String> {
    match part {
        Part::On => Ok(json!(state.dwFlags.0 & SSF_SOUNDSENTRYON.0 != 0)),
        // A program can register a signal of its own. That is not one of our choices.
        Part::Style if state.iWindowsEffect.0 <= SSWF_DISPLAY.0 => {
            Ok(json!(state.iWindowsEffect.0))
        }
        Part::Style => Err(custom()),
    }
}
fn put(state: &mut SOUNDSENTRYW, part: Part, value: &Value) -> Result<(), String> {
    match part {
        Part::On => {
            let others = state.dwFlags.0 & !SSF_SOUNDSENTRYON.0;
            state.dwFlags = SOUNDSENTRY_FLAGS(others | u32::from(switch(value)?));
        }
        Part::Style => state.iWindowsEffect = SOUNDSENTRY_WINDOWS_EFFECT(word(value)?),
    }
    Ok(())
}

pub(super) fn read(part: Part) -> Result<Value, String> {
    get(&load()?, part)
}
pub(super) fn write(part: Part, value: &Value) -> Result<(), String> {
    let mut state = load()?;
    get(&state, part)?;
    put(&mut state, part, value)?;
    // SAFETY: the structure Windows just filled, with one field changed. Its reserved
    // pointer comes from Windows and the call retains nothing.
    unsafe {
        SystemParametersInfoW(
            SPI_SETSOUNDSENTRY,
            state.cbSize,
            Some((&raw mut state).cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| write_error("SPI_SETSOUNDSENTRY", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_alerts_keeps_the_chosen_signal() {
        let mut state = SOUNDSENTRYW {
            dwFlags: SSF_AVAILABLE,
            iWindowsEffect: SSWF_TITLE,
            ..Default::default()
        };
        put(&mut state, Part::On, &json!(true)).unwrap();
        assert_eq!(state.dwFlags.0, 3);
        assert_eq!(get(&state, Part::Style), Ok(json!(1)));
        put(&mut state, Part::Style, &json!(3)).unwrap();
        assert_eq!(get(&state, Part::On), Ok(json!(true)));
        put(&mut state, Part::On, &json!(false)).unwrap();
        assert_eq!((state.dwFlags.0, state.iWindowsEffect.0), (2, 3));
        state.iWindowsEffect = SSWF_CUSTOM;
        assert!(get(&state, Part::Style).is_err());
    }
}
