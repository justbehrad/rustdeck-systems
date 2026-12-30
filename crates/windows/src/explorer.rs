//! Current-user Explorer preferences on Windows 11. The SSF selector sent to
//! SHGetSetSettings and the corresponding SHELLSTATE bit are different numbers.
//! Existing Explorer views may keep their previous appearance until reopened.
use crate::Reading;
use serde_json::Value;
use windows::{
    Win32::{
        Foundation::LPARAM,
        UI::{
            Shell::{
                ABM_GETSTATE, ABM_GETTASKBARPOS, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE,
                APPBARDATA, SHAppBarMessage, SHELLSTATEA, SHGetSetSettings, SSF_AUTOCHECKSELECT,
                SSF_DOUBLECLICKINWEBVIEW, SSF_HIDEICONS, SSF_ICONSONLY, SSF_MASK,
                SSF_NOCONFIRMRECYCLE, SSF_SEPPROCESS, SSF_SHOWALLOBJECTS, SSF_SHOWCOMPCOLOR,
                SSF_SHOWEXTENSIONS, SSF_SHOWINFOTIP, SSF_SHOWSTATUSBAR, SSF_SHOWSUPERHIDDEN,
                SSF_SHOWTYPEOVERLAY,
            },
            WindowsAndMessaging::FindWindowW,
        },
    },
    core::w,
};

const TASKBAR: &str = "taskbar.autoHide";

#[derive(Clone, Copy)]
struct Flag {
    selector: SSF_MASK,
    first: i32,
    last: i32,
    inverted: bool,
}

fn flag(id: &str) -> Result<Flag, String> {
    // Both bitfields follow the declaration order in shlobj_core.h. Only one
    // bit and one SSF selector may be set. Never write a snapshot back wholesale.
    let (selector, first, last, inverted) = match id {
        "explorer.showHidden" => (SSF_SHOWALLOBJECTS, 1, 0, false),
        "explorer.showExtensions" => (SSF_SHOWEXTENSIONS, 1 << 1, 0, false),
        "explorer.confirmRecycle" => (SSF_NOCONFIRMRECYCLE, 1 << 2, 0, true),
        "explorer.colorNames" => (SSF_SHOWCOMPCOLOR, 1 << 4, 0, false),
        // Windows stores whether a double click is needed.
        "explorer.singleClick" => (SSF_DOUBLECLICKINWEBVIEW, 1 << 5, 0, true),
        "explorer.infoTips" => (SSF_SHOWINFOTIP, 1 << 11, 0, false),
        "explorer.showProtected" => (SSF_SHOWSUPERHIDDEN, 1 << 15, 0, false),
        "desktop.showIcons" => (SSF_HIDEICONS, 1 << 12, 0, true),
        "explorer.separateProcess" => (SSF_SEPPROCESS, 0, 1, false),
        "explorer.checkboxes" => (SSF_AUTOCHECKSELECT, 0, 1 << 3, false),
        "explorer.thumbnails" => (SSF_ICONSONLY, 0, 1 << 4, true),
        "explorer.typeOverlay" => (SSF_SHOWTYPEOVERLAY, 0, 1 << 5, false),
        "explorer.statusBar" => (SSF_SHOWSTATUSBAR, 0, 1 << 6, false),
        _ => return Err("2: Unknown Explorer preference".into()),
    };
    Ok(Flag {
        selector,
        first,
        last,
        inverted,
    })
}

impl Flag {
    fn encode(self, enabled: bool) -> SHELLSTATEA {
        let mut state = SHELLSTATEA::default();
        if enabled != self.inverted {
            state._bitfield1 = self.first;
            state._bitfield2 = self.last;
        }
        state
    }

    fn decode(self, state: SHELLSTATEA) -> bool {
        (state._bitfield1 & self.first != 0 || state._bitfield2 & self.last != 0) != self.inverted
    }

    fn read_with(self, mut get: impl FnMut(&mut SHELLSTATEA)) -> Result<bool, String> {
        // This API has no return value. A field left untouched by the shell
        // would look like a valid false (or true for negative options). Require
        // the same reading from opposite starting points, also rejecting races.
        let mut off = self.encode(false);
        let mut on = self.encode(true);
        get(&mut off);
        get(&mut on);
        let value = self.decode(off);
        if value != self.decode(on) {
            return Err("3: Explorer did not return a stable value. Check Folder Options.".into());
        }
        Ok(value)
    }
}

fn taskbar() -> Result<(APPBARDATA, u32), String> {
    const MISSING: &str = "3: The Windows taskbar is unavailable in this session.";
    // The Windows 11 taskbar and desktop may run in different processes.
    // SAFETY: the class string is terminated. The primary taskbar's window
    // handle is borrowed only for this operation. Shell32 handles the messages.
    let window = unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.map_err(|_| MISSING)?;
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: window,
        ..Default::default()
    };
    // ABM_GETSTATE can legitimately return zero. First verify the system taskbar
    // responds. Both synchronous messages use a live, initialized APPBARDATA.
    // SAFETY: neither message retains the supplied pointer.
    let state = unsafe {
        if SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) == 0 {
            return Err(MISSING.into());
        }
        SHAppBarMessage(ABM_GETSTATE, &mut data)
    };
    if state & !((ABS_AUTOHIDE | ABS_ALWAYSONTOP) as usize) != 0 {
        return Err(crate::custom());
    }
    Ok((data, state as u32))
}

fn set_auto_hide(state: u32, enabled: bool) -> u32 {
    (state & !ABS_AUTOHIDE) | if enabled { ABS_AUTOHIDE } else { 0 }
}

fn current(id: &str) -> Result<bool, String> {
    if id == TASKBAR {
        return Ok(taskbar()?.1 & ABS_AUTOHIDE != 0);
    }
    let flag = flag(id)?;
    flag.read_with(|state| {
        // SAFETY: state is an initialized SHELLSTATE temporary, exclusively
        // borrowed until this read of a single documented field returns.
        unsafe { SHGetSetSettings(Some(state), flag.selector, false) }
    })
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    Ok(Value::Bool(current(id)?).into())
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let enabled = crate::switch(value)?;
    if id == TASKBAR {
        let (mut data, state) = taskbar()?;
        data.lParam = LPARAM(set_auto_hide(state, enabled) as isize);
        // SAFETY: data includes the live taskbar handle, size and requested flags.
        // ABM_SETSTATE is synchronous and its return value is always TRUE.
        unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
    } else {
        let flag = flag(id)?;
        let mut state = flag.encode(enabled);
        // SAFETY: this synchronous call consumes only the selected bit of state.
        unsafe { SHGetSetSettings(Some(&mut state), flag.selector, true) };
    }
    // Policy can prevent a change. Neither shell setter indicates rejection.
    // The engine also checks the observed value before recording a verified run.
    if current(id).map_err(|_| "5: Could not verify the Windows shell preference.")? != enabled {
        return Err("3: Windows did not accept the shell preference. Check your policies.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn shell_flags_are_distinct_and_never_affect_another_preference() {
        let mut selectors = BTreeSet::new();
        let mut fields = BTreeSet::new();
        for spec in domain::settings::all().filter(|s| {
            s.id.starts_with("explorer.") || s.id == "desktop.showIcons" || s.id == TASKBAR
        }) {
            assert_eq!(spec.kind, domain::Kind::Switch);
            assert!(write(spec.id, &Value::Null).is_err());
            if spec.id == TASKBAR {
                continue;
            }
            let f = flag(spec.id).unwrap();
            assert_eq!(f.selector.0.count_ones(), 1);
            assert!(selectors.insert(f.selector.0));
            assert_eq!(f.first.count_ones() + f.last.count_ones(), 1);
            assert!(fields.insert((f.first, f.last)));
            assert!(f.read_with(|_| {}).is_err(), "ignored {}", spec.id);
            for value in [true, false] {
                assert_eq!(f.read_with(|s| *s = f.encode(value)), Ok(value));
            }
        }
        assert_eq!(fields.len(), 13);
        assert!(flag("explorer.unknown").is_err());
    }

    #[test]
    fn negative_shell_fields_use_positive_user_facing_values() {
        let mut raw = SHELLSTATEA::default();
        for id in [
            "desktop.showIcons",
            "explorer.confirmRecycle",
            "explorer.thumbnails",
            "explorer.singleClick",
        ] {
            assert!(flag(id).unwrap().decode(raw));
        }
        raw._bitfield1 = (1 << 12) | (1 << 2) | (1 << 5);
        raw._bitfield2 = 1 << 4;
        for id in [
            "desktop.showIcons",
            "explorer.confirmRecycle",
            "explorer.thumbnails",
            "explorer.singleClick",
        ] {
            assert!(!flag(id).unwrap().decode(raw));
        }
        assert!(!flag("explorer.showExtensions").unwrap().decode(raw));
        assert!(!flag("explorer.statusBar").unwrap().decode(raw));
    }

    #[test]
    fn taskbar_auto_hide_preserves_other_flags() {
        for original in [0, ABS_ALWAYSONTOP] {
            assert_eq!(set_auto_hide(original, true), original | ABS_AUTOHIDE);
            assert_eq!(set_auto_hide(original | ABS_AUTOHIDE, false), original);
        }
    }
}
