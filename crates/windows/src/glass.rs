//! Explicit opt-in GPU backdrop. The caller must keep an opaque alternative
//! until Running, and detach on transparency policy changes and before close.
use rf_glass::{GlassState, LookParams};
use std::{cell::RefCell, collections::BTreeMap};

thread_local! {
    // Called on the window thread. Avoid queuing GPU commands on every paint.
    static TINTS:RefCell<BTreeMap<isize,bool>>=const{RefCell::new(BTreeMap::new())};
}

/// Values are percentages in the order frost, tint, refraction, saturation.
/// A failed attachment stays failed until an explicit detach and retry.
pub fn glass(hwnd: isize, dark: bool, params: Option<[f32; 4]>) -> bool {
    if hwnd == 0 {
        return false;
    }
    let state = rf_glass::state(hwnd);
    let Some([frost, tint, refraction, saturation]) = params else {
        if !matches!(state, GlassState::Off) {
            rf_glass::detach(hwnd);
            TINTS.with_borrow_mut(|map| map.remove(&hwnd));
        }
        return false;
    };
    if matches!(state, GlassState::Failed(_)) {
        return false;
    }
    rf_glass::set_look(LookParams {
        frost,
        tint,
        refraction,
        saturation,
    });
    if matches!(state, GlassState::Off) {
        if !rf_glass::attach(hwnd, dark) {
            return false;
        }
        rf_glass::set_freeze_when_behind(true);
        rf_glass::set_freezable(hwnd, true);
        TINTS.with_borrow_mut(|map| map.insert(hwnd, dark));
    } else if TINTS.with_borrow_mut(|map| map.insert(hwnd, dark)) != Some(dark) {
        rf_glass::set_dark(hwnd, dark);
    }
    matches!(rf_glass::state(hwnd), GlassState::Running)
}

/// Poll briefly while true. Stop polling on both success and failure.
pub fn glass_starting(hwnd: isize) -> bool {
    matches!(rf_glass::state(hwnd), GlassState::Starting)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_window_never_opens_capture() {
        assert!(!glass(0, true, Some([50.; 4])));
        assert!(!glass(0, true, None));
        assert!(!glass_starting(0));
    }
}
