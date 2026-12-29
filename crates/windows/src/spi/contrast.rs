//! The contrast theme and its keyboard shortcut. HIGHCONTRAST names the theme through a
//! pointer, so it cannot be exchanged as plain numbers like the other key features.
//! <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-highcontrastw>
use crate::{error, write_error};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::PWSTR,
};

/// Flags a caller may set. Windows reports, but does not accept, that the shortcut exists.
const STORED: u32 = 0x3f;

/// The state together with the theme name, which Windows allocates for the caller.
struct State(HIGHCONTRASTW);
impl Drop for State {
    fn drop(&mut self) {
        if !self.0.lpszDefaultScheme.is_null() {
            // SAFETY: SPI_GETHIGHCONTRAST allocated this string with LocalAlloc for the
            // caller. State owns it and is dropped once.
            unsafe { LocalFree(Some(HLOCAL(self.0.lpszDefaultScheme.0.cast()))) };
        }
    }
}

fn load() -> Result<State, String> {
    let mut state = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: HIGHCONTRASTW_FLAGS(0),
        lpszDefaultScheme: PWSTR::null(),
    };
    // SAFETY: the structure is initialized, writable and announces its size twice.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            state.cbSize,
            Some((&raw mut state).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| error("SPI_GETHIGHCONTRAST", e))?;
    Ok(State(state))
}

fn get(flags: u32, bit: HIGHCONTRASTW_FLAGS) -> Result<bool, String> {
    if flags & HCF_AVAILABLE.0 == 0 {
        return Err("3: Windows marks contrast themes as unavailable.".into());
    }
    Ok(flags & bit.0 != 0)
}
fn put(flags: u32, bit: HIGHCONTRASTW_FLAGS, on: bool) -> u32 {
    let others = flags & STORED & !bit.0;
    // Only switching the theme itself may repaint every window.
    let quiet = if bit == HCF_HIGHCONTRASTON {
        0
    } else {
        HCF_OPTION_NOTHEMECHANGE.0
    };
    others | quiet | if on { bit.0 } else { 0 }
}

pub(super) fn read(bit: HIGHCONTRASTW_FLAGS) -> Result<bool, String> {
    get(load()?.0.dwFlags.0, bit)
}

pub(super) fn write(bit: HIGHCONTRASTW_FLAGS, on: bool) -> Result<(), String> {
    let mut state = load()?;
    let flags = state.0.dwFlags.0;
    get(flags, bit)?;
    state.0.dwFlags = HIGHCONTRASTW_FLAGS(put(flags, bit, on));
    // SAFETY: the same structure Windows filled, with one flag changed. The theme name
    // stays valid until State is dropped after this synchronous call.
    unsafe {
        SystemParametersInfoW(
            SPI_SETHIGHCONTRAST,
            state.0.cbSize,
            Some((&raw mut state.0).cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| write_error("SPI_SETHIGHCONTRAST", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_contrast_flag_changes_and_only_the_theme_repaints() {
        let reported = 0x7e;
        for bit in [HCF_HOTKEYACTIVE, HCF_CONFIRMHOTKEY, HCF_HOTKEYSOUND] {
            assert_eq!(get(reported, bit), Ok(true));
            let off = put(reported, bit, false);
            assert_eq!(off & STORED, reported & STORED & !bit.0);
            assert_ne!(off & HCF_OPTION_NOTHEMECHANGE.0, 0);
            assert_eq!(put(off, bit, true) & STORED, reported & STORED);
        }
        let on = put(reported, HCF_HIGHCONTRASTON, true);
        assert_eq!(on, 0x3f);
        assert_eq!(on & HCF_HOTKEYAVAILABLE.0, 0);
        assert_eq!(put(on, HCF_HIGHCONTRASTON, false), 0x3e);
        assert!(get(0x3d, HCF_HOTKEYACTIVE).is_err());
    }
}
