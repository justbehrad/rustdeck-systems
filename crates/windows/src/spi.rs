//! SystemParametersInfoW actions have different conventions even for scalars.
//! See https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow
use serde_json::{Value, json};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::*;

enum Encoding {
    Ui,
    Pv,
    // Most Boolean actions use pvParam, but a few require uiParam.
    Bool,
    UiBool,
    Lines,
    Animation,
    // A switch that Windows stores as two particular pvParam values.
    Pair {
        off: u32,
        on: u32,
    },
    // SPI_GETMOUSE and SPI_SETMOUSE exchange both thresholds and acceleration.
    Acceleration,
    Record(Record),
    /// A numeric field, by DWORD position, of the structure SPI_GETMOUSEKEYS returns.
    MouseKeysField(usize),
}

/// One switch inside a structure that Windows reads and writes as a whole. Every
/// supported structure consists of DWORD-sized fields, starts with its own size and
/// keeps its switches in the second field.
#[derive(Clone, Copy)]
struct Record {
    words: usize,
    bit: u32,
    /// Bits a caller may set. The rest describe momentary keyboard or button state.
    stored: u32,
    /// Read-only bit that reports whether the feature exists. Zero when undocumented.
    available: u32,
}

const RECORD_WORDS: usize = 7;
const _: () = {
    assert!(size_of::<STICKYKEYS>() == 2 * 4);
    assert!(size_of::<TOGGLEKEYS>() == 2 * 4);
    assert!(size_of::<FILTERKEYS>() == 6 * 4);
    assert!(size_of::<MOUSEKEYS>() == RECORD_WORDS * 4);
    assert!(size_of::<AUDIODESCRIPTION>() == 3 * 4);
};

const fn sticky(bit: STICKYKEYS_FLAGS) -> Encoding {
    // Latched and locked modifiers occupy the high bits.
    Encoding::Record(Record {
        words: 2,
        bit: bit.0,
        stored: 0x1ff,
        available: SKF_AVAILABLE.0,
    })
}
const fn toggle(bit: u32) -> Encoding {
    Encoding::Record(Record {
        words: 2,
        bit,
        stored: 0x3f,
        available: TKF_AVAILABLE,
    })
}
const fn filter(bit: u32) -> Encoding {
    Encoding::Record(Record {
        words: 6,
        bit,
        stored: 0x7f,
        available: FKF_AVAILABLE,
    })
}
const fn mouse_keys(bit: u32) -> Encoding {
    Encoding::Record(mouse_record(bit))
}
const fn mouse_record(bit: u32) -> Record {
    // Selected and pressed buttons occupy the high bits.
    Record {
        words: RECORD_WORDS,
        bit,
        stored: 0xff,
        available: MKF_AVAILABLE,
    }
}

const FOCUSED_WINDOW: u32 = 0;
const WINDOW_UNDER_POINTER: u32 = 2;
const SMOOTHING_STANDARD: u32 = 1;
const SMOOTHING_CLEARTYPE: u32 = 2;

// The two states written by the Windows mouse control panel.
const ACCELERATION_OFF: [i32; 3] = [0, 0, 0];
const ACCELERATION_ON: [i32; 3] = [6, 10, 1];

// Settings without an SPI_GET counterpart use the documented function instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Parameter(u32),
    DoubleClickTime,
    Metric(i32),
}

struct Action {
    get: Source,
    set: SYSTEM_PARAMETERS_INFO_ACTION,
    encoding: Encoding,
}

fn action(id: &str) -> Result<Action, String> {
    use Encoding::*;
    let metric = |index: SYSTEM_METRICS_INDEX, set, encoding| {
        Ok(Action {
            get: Source::Metric(index.0),
            set,
            encoding,
        })
    };
    let (get, set, encoding) = match id {
        "mouse.speed" => (SPI_GETMOUSESPEED, SPI_SETMOUSESPEED, Pv),
        "mouse.lines" => (SPI_GETWHEELSCROLLLINES, SPI_SETWHEELSCROLLLINES, Lines),
        "mouse.chars" => (SPI_GETWHEELSCROLLCHARS, SPI_SETWHEELSCROLLCHARS, Ui),
        "mouse.locate" => (SPI_GETMOUSESONAR, SPI_SETMOUSESONAR, Bool),
        "mouse.hideTyping" => (SPI_GETMOUSEVANISH, SPI_SETMOUSEVANISH, Bool),
        "keyboard.delay" => (SPI_GETKEYBOARDDELAY, SPI_SETKEYBOARDDELAY, Ui),
        "keyboard.rate" => (SPI_GETKEYBOARDSPEED, SPI_SETKEYBOARDSPEED, Ui),
        "keyboard.cues" => (SPI_GETKEYBOARDCUES, SPI_SETKEYBOARDCUES, Bool),
        "mouse.snap" => (SPI_GETSNAPTODEFBUTTON, SPI_SETSNAPTODEFBUTTON, UiBool),
        "mouse.clickLock" => (SPI_GETMOUSECLICKLOCK, SPI_SETMOUSECLICKLOCK, Bool),
        "mouse.shadow" => (SPI_GETCURSORSHADOW, SPI_SETCURSORSHADOW, Bool),
        "mouse.hoverTime" => (SPI_GETMOUSEHOVERTIME, SPI_SETMOUSEHOVERTIME, Ui),
        "mouse.hoverWidth" => (SPI_GETMOUSEHOVERWIDTH, SPI_SETMOUSEHOVERWIDTH, Ui),
        "mouse.hoverHeight" => (SPI_GETMOUSEHOVERHEIGHT, SPI_SETMOUSEHOVERHEIGHT, Ui),
        "keyboard.preference" => (SPI_GETKEYBOARDPREF, SPI_SETKEYBOARDPREF, UiBool),
        "accessibility.animations" => {
            (SPI_GETCLIENTAREAANIMATION, SPI_SETCLIENTAREAANIMATION, Bool)
        }
        "accessibility.showSounds" => (SPI_GETSHOWSOUNDS, SPI_SETSHOWSOUNDS, UiBool),
        "accessibility.focusWidth" => (SPI_GETFOCUSBORDERWIDTH, SPI_SETFOCUSBORDERWIDTH, Pv),
        "accessibility.focusHeight" => (SPI_GETFOCUSBORDERHEIGHT, SPI_SETFOCUSBORDERHEIGHT, Pv),
        "accessibility.messageDuration" => (SPI_GETMESSAGEDURATION, SPI_SETMESSAGEDURATION, Pv),
        "effects.comboAnimation" => (SPI_GETCOMBOBOXANIMATION, SPI_SETCOMBOBOXANIMATION, Bool),
        "effects.smoothLists" => (
            SPI_GETLISTBOXSMOOTHSCROLLING,
            SPI_SETLISTBOXSMOOTHSCROLLING,
            Bool,
        ),
        "effects.menuAnimation" => (SPI_GETMENUANIMATION, SPI_SETMENUANIMATION, Bool),
        "effects.menuFade" => (SPI_GETMENUFADE, SPI_SETMENUFADE, Bool),
        "effects.selectionFade" => (SPI_GETSELECTIONFADE, SPI_SETSELECTIONFADE, Bool),
        "effects.tooltipAnimation" => (SPI_GETTOOLTIPANIMATION, SPI_SETTOOLTIPANIMATION, Bool),
        "effects.tooltipFade" => (SPI_GETTOOLTIPFADE, SPI_SETTOOLTIPFADE, Bool),
        "effects.menuDelay" => (SPI_GETMENUSHOWDELAY, SPI_SETMENUSHOWDELAY, Ui),
        "effects.dropShadow" => (SPI_GETDROPSHADOW, SPI_SETDROPSHADOW, Bool),
        "system.beep" => (SPI_GETBEEP, SPI_SETBEEP, UiBool),
        "display.smoothing" => (SPI_GETFONTSMOOTHING, SPI_SETFONTSMOOTHING, UiBool),
        "accessibility.caretWidth" => (SPI_GETCARETWIDTH, SPI_SETCARETWIDTH, Pv),
        "system.arrange" => (SPI_GETWINARRANGING, SPI_SETWINARRANGING, Bool),
        "system.dock" => (SPI_GETDOCKMOVING, SPI_SETDOCKMOVING, Bool),
        "system.dragRestore" => (SPI_GETDRAGFROMMAXIMIZE, SPI_SETDRAGFROMMAXIMIZE, Bool),
        "system.snapSize" => (SPI_GETSNAPSIZING, SPI_SETSNAPSIZING, Bool),
        "system.dragContent" => (SPI_GETDRAGFULLWINDOWS, SPI_SETDRAGFULLWINDOWS, UiBool),
        "mouse.doubleClickTime" => {
            return Ok(Action {
                get: Source::DoubleClickTime,
                set: SPI_SETDOUBLECLICKTIME,
                encoding: Ui,
            });
        }
        "mouse.swapButtons" => return metric(SM_SWAPBUTTON, SPI_SETMOUSEBUTTONSWAP, UiBool),
        "mouse.doubleClickWidth" => return metric(SM_CXDOUBLECLK, SPI_SETDOUBLECLKWIDTH, Ui),
        "mouse.doubleClickHeight" => return metric(SM_CYDOUBLECLK, SPI_SETDOUBLECLKHEIGHT, Ui),
        "mouse.dragWidth" => return metric(SM_CXDRAG, SPI_SETDRAGWIDTH, Ui),
        "mouse.dragHeight" => return metric(SM_CYDRAG, SPI_SETDRAGHEIGHT, Ui),
        "mouse.precision" => (SPI_GETMOUSE, SPI_SETMOUSE, Acceleration),
        "mouse.hoverScroll" => (
            SPI_GETMOUSEWHEELROUTING,
            SPI_SETMOUSEWHEELROUTING,
            Pair {
                off: FOCUSED_WINDOW,
                on: WINDOW_UNDER_POINTER,
            },
        ),
        "mouse.clickLockTime" => (SPI_GETMOUSECLICKLOCKTIME, SPI_SETMOUSECLICKLOCKTIME, Pv),
        "accessibility.stickyKeys" => (
            SPI_GETSTICKYKEYS,
            SPI_SETSTICKYKEYS,
            sticky(SKF_STICKYKEYSON),
        ),
        "accessibility.stickyShortcut" => (
            SPI_GETSTICKYKEYS,
            SPI_SETSTICKYKEYS,
            sticky(SKF_HOTKEYACTIVE),
        ),
        "accessibility.toggleKeys" => (
            SPI_GETTOGGLEKEYS,
            SPI_SETTOGGLEKEYS,
            toggle(TKF_TOGGLEKEYSON),
        ),
        "accessibility.toggleShortcut" => (
            SPI_GETTOGGLEKEYS,
            SPI_SETTOGGLEKEYS,
            toggle(TKF_HOTKEYACTIVE),
        ),
        "accessibility.filterKeys" => (
            SPI_GETFILTERKEYS,
            SPI_SETFILTERKEYS,
            filter(FKF_FILTERKEYSON),
        ),
        "accessibility.filterShortcut" => (
            SPI_GETFILTERKEYS,
            SPI_SETFILTERKEYS,
            filter(FKF_HOTKEYACTIVE),
        ),
        "accessibility.mouseKeys" => (
            SPI_GETMOUSEKEYS,
            SPI_SETMOUSEKEYS,
            mouse_keys(MKF_MOUSEKEYSON),
        ),
        "accessibility.mouseKeysShortcut" => (
            SPI_GETMOUSEKEYS,
            SPI_SETMOUSEKEYS,
            mouse_keys(MKF_HOTKEYACTIVE),
        ),
        "accessibility.stickySound" => (
            SPI_GETSTICKYKEYS,
            SPI_SETSTICKYKEYS,
            sticky(SKF_AUDIBLEFEEDBACK),
        ),
        "accessibility.stickyLock" => (SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, sticky(SKF_TRISTATE)),
        "accessibility.stickyTwoKeysOff" => {
            (SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, sticky(SKF_TWOKEYSOFF))
        }
        "accessibility.stickyShortcutSound" => (
            SPI_GETSTICKYKEYS,
            SPI_SETSTICKYKEYS,
            sticky(SKF_HOTKEYSOUND),
        ),
        "accessibility.toggleShortcutSound" => (
            SPI_GETTOGGLEKEYS,
            SPI_SETTOGGLEKEYS,
            toggle(TKF_HOTKEYSOUND),
        ),
        "accessibility.filterClick" => (SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, filter(FKF_CLICKON)),
        "accessibility.filterShortcutSound" => (
            SPI_GETFILTERKEYS,
            SPI_SETFILTERKEYS,
            filter(FKF_HOTKEYSOUND),
        ),
        "accessibility.mouseKeysShortcutSound" => (
            SPI_GETMOUSEKEYS,
            SPI_SETMOUSEKEYS,
            mouse_keys(MKF_HOTKEYSOUND),
        ),
        "accessibility.mouseKeysModifiers" => (
            SPI_GETMOUSEKEYS,
            SPI_SETMOUSEKEYS,
            mouse_keys(MKF_MODIFIERS),
        ),
        "accessibility.mouseKeysNumLock" => (
            SPI_GETMOUSEKEYS,
            SPI_SETMOUSEKEYS,
            mouse_keys(MKF_REPLACENUMBERS),
        ),
        "accessibility.mouseKeysSpeed" => (SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS, MouseKeysField(2)),
        "accessibility.mouseKeysRamp" => (SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS, MouseKeysField(3)),
        "accessibility.touchFeedback" => {
            (SPI_GETCONTACTVISUALIZATION, SPI_SETCONTACTVISUALIZATION, Pv)
        }
        "accessibility.hideBackgrounds" => (
            SPI_GETDISABLEOVERLAPPEDCONTENT,
            SPI_SETDISABLEOVERLAPPEDCONTENT,
            Bool,
        ),
        "accessibility.audioDescription" => (
            SPI_GETAUDIODESCRIPTION,
            SPI_SETAUDIODESCRIPTION,
            // The second field is a BOOL. The third holds the preferred language.
            Record(self::Record {
                words: 3,
                bit: 1,
                stored: 1,
                available: 0,
            }),
        ),
        "display.clearType" => (
            SPI_GETFONTSMOOTHINGTYPE,
            SPI_SETFONTSMOOTHINGTYPE,
            Pair {
                off: SMOOTHING_STANDARD,
                on: SMOOTHING_CLEARTYPE,
            },
        ),
        "display.subpixelRgb" => (
            SPI_GETFONTSMOOTHINGORIENTATION,
            SPI_SETFONTSMOOTHINGORIENTATION,
            Bool,
        ),
        "system.screenSaverDelay" => (SPI_GETSCREENSAVETIMEOUT, SPI_SETSCREENSAVETIMEOUT, Ui),
        "mouse.trails" => (SPI_GETMOUSETRAILS, SPI_SETMOUSETRAILS, Ui),
        "display.clearTypeContrast" => (
            SPI_GETFONTSMOOTHINGCONTRAST,
            SPI_SETFONTSMOOTHINGCONTRAST,
            Pv,
        ),
        "system.hoverActivate" => (
            SPI_GETACTIVEWINDOWTRACKING,
            SPI_SETACTIVEWINDOWTRACKING,
            Bool,
        ),
        "system.hoverRaise" => (SPI_GETACTIVEWNDTRKZORDER, SPI_SETACTIVEWNDTRKZORDER, Bool),
        "system.hoverDelay" => (SPI_GETACTIVEWNDTRKTIMEOUT, SPI_SETACTIVEWNDTRKTIMEOUT, Pv),
        "system.flashCount" => (SPI_GETFOREGROUNDFLASHCOUNT, SPI_SETFOREGROUNDFLASHCOUNT, Pv),
        "effects.windowAnimation" => (SPI_GETANIMATION, SPI_SETANIMATION, Animation),
        "effects.iconWrap" => (SPI_GETICONTITLEWRAP, SPI_SETICONTITLEWRAP, UiBool),
        "effects.flatMenus" => (SPI_GETFLATMENU, SPI_SETFLATMENU, Bool),
        "effects.rightMenus" => (SPI_GETMENUDROPALIGNMENT, SPI_SETMENUDROPALIGNMENT, UiBool),
        "effects.hotTracking" => (SPI_GETHOTTRACKING, SPI_SETHOTTRACKING, Bool),
        "effects.gradientTitles" => (SPI_GETGRADIENTCAPTIONS, SPI_SETGRADIENTCAPTIONS, Bool),
        _ => return Err("3: Unknown SPI action".into()),
    };
    Ok(Action {
        get: Source::Parameter(get.0),
        set,
        encoding,
    })
}

/// A value we could not restore must stay read-only, like an out of range number.
fn custom() -> String {
    "3: Windows reports a custom value that cannot be restored here. Use the Windows control panel."
        .into()
}

impl Record {
    fn get(&self, flags: u32) -> Result<bool, String> {
        if self.available != 0 && flags & self.available == 0 {
            return Err("3: Windows marks this feature as unavailable in its stored flags.".into());
        }
        Ok(flags & self.bit != 0)
    }
    fn put(&self, flags: u32, on: bool) -> u32 {
        let others = flags & self.stored & !self.bit;
        if on { others | self.bit } else { others }
    }
    /// Reads the complete structure, so a write can return the other fields unchanged.
    fn load(&self, op: SYSTEM_PARAMETERS_INFO_ACTION) -> Result<[u32; RECORD_WORDS], String> {
        let mut words = [0; RECORD_WORDS];
        words[0] = self.size();
        self.call(op, &mut words, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
            .map_err(|e| super::error("SPI_GET structure", e))?;
        Ok(words)
    }
    fn size(&self) -> u32 {
        (self.words * size_of::<u32>()) as u32
    }
    fn call(
        &self,
        op: SYSTEM_PARAMETERS_INFO_ACTION,
        words: &mut [u32; RECORD_WORDS],
        flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    ) -> windows::core::Result<()> {
        // SAFETY: the array is aligned, initialized and at least as large as the
        // structure selected by op, whose size is in both places User32 checks.
        // The call is synchronous and retains no pointer.
        unsafe { SystemParametersInfoW(op, self.size(), Some(words.as_mut_ptr().cast()), flags) }
    }
}

fn acceleration(values: [i32; 3]) -> Result<bool, String> {
    match values {
        ACCELERATION_OFF => Ok(false),
        ACCELERATION_ON => Ok(true),
        _ => Err(custom()),
    }
}

fn mouse(
    op: SYSTEM_PARAMETERS_INFO_ACTION,
    values: &mut [i32; 3],
    flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
) -> windows::core::Result<()> {
    // SAFETY: op is SPI_GETMOUSE or SPI_SETMOUSE. Both use an array of exactly three
    // integers during this synchronous call and retain no pointer.
    unsafe { SystemParametersInfoW(op, 0, Some(values.as_mut_ptr().cast()), flags) }
}

impl Action {
    fn decode(&self, bits: u32) -> Result<Value, String> {
        Ok(match self.encoding {
            Encoding::Pair { off, on } => match bits {
                _ if bits == on => json!(true),
                _ if bits == off => json!(false),
                _ => return Err(custom()),
            },
            Encoding::Bool | Encoding::UiBool | Encoding::Animation => json!(bits != 0),
            Encoding::Lines if bits == u32::MAX => json!({"mode":"page"}),
            Encoding::Lines => json!({"mode":"lines","count":bits}),
            Encoding::Record(record) => json!(record.get(bits)?),
            Encoding::Ui | Encoding::Pv | Encoding::MouseKeysField(_) => json!(bits),
            Encoding::Acceleration => return Err("3: Not a scalar parameter".into()),
        })
    }

    fn params(&self, value: &Value) -> Result<(u32, u32), String> {
        Ok(match self.encoding {
            Encoding::Pair { off, on } => (0, if switch(value)? { on } else { off }),
            Encoding::Bool | Encoding::Animation => (0, u32::from(switch(value)?)),
            Encoding::UiBool => (u32::from(switch(value)?), 0),
            Encoding::Record(_) | Encoding::MouseKeysField(_) | Encoding::Acceleration => {
                return Err("3: Not a scalar parameter".into());
            }
            Encoding::Pv => (0, word(value)?),
            Encoding::Ui => (word(value)?, 0),
            Encoding::Lines if value["mode"] == "page" => (u32::MAX, 0),
            Encoding::Lines => (word(&value["count"])?, 0),
        })
    }
}

fn word(value: &Value) -> Result<u32, String> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| "2: Expected unsigned DWORD".into())
}

fn switch(value: &Value) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| "2: Expected boolean".to_string())
}

// Unlike the scalar GETs and SETs, both ANIMATION actions require the structure's
// size in two places. Keep the pointer local for the duration of this call.
fn animation(
    op: SYSTEM_PARAMETERS_INFO_ACTION,
    enabled: bool,
    flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
) -> windows::core::Result<bool> {
    let mut info = ANIMATIONINFO {
        cbSize: size_of::<ANIMATIONINFO>() as u32,
        iMinAnimate: i32::from(enabled),
    };
    // SAFETY: op is SPI_GETANIMATION or SPI_SETANIMATION and info is an initialized
    // stack value owned here. User32 uses it synchronously and retains no pointer.
    unsafe { SystemParametersInfoW(op, info.cbSize, Some((&raw mut info).cast()), flags) }?;
    Ok(info.iMinAnimate != 0)
}

pub(super) fn read(id: &str) -> Result<Value, String> {
    let action = action(id)?;
    let get = match action.get {
        Source::Parameter(get) => SYSTEM_PARAMETERS_INFO_ACTION(get),
        // SAFETY: the documented getter has no parameters or resource lifetimes.
        Source::DoubleClickTime => return Ok(json!(unsafe { GetDoubleClickTime() })),
        Source::Metric(index) => {
            // The setters take unscaled pixels. Ask at 96 DPI to compare the same unit.
            // SAFETY: a documented metric index and DPI, without pointers.
            let n = unsafe { GetSystemMetricsForDpi(SYSTEM_METRICS_INDEX(index), 96) };
            return action.decode(u32::try_from(n).map_err(|_| custom())?);
        }
    };
    match action.encoding {
        Encoding::Acceleration => {
            let mut values = [0; 3];
            mouse(get, &mut values, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
                .map_err(|e| super::error("SPI_GETMOUSE", e))?;
            return acceleration(values).map(Value::Bool);
        }
        Encoding::Record(record) => return action.decode(record.load(get)?[1]),
        Encoding::MouseKeysField(field) => {
            let record = mouse_record(0);
            let words = record.load(get)?;
            record.get(words[1])?;
            return action.decode(words[field]);
        }
        _ => {}
    }
    if matches!(action.encoding, Encoding::Animation) {
        return animation(get, false, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
            .map(Value::Bool)
            .map_err(|e| super::error("SPI_GETANIMATION", e));
    }
    let mut bits = 0_u32;
    // SAFETY: every listed GET returns one four-byte INT, UINT or BOOL.
    // The aligned destination is live until this synchronous call returns.
    unsafe {
        SystemParametersInfoW(
            get,
            0,
            Some((&raw mut bits).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| super::error("SPI_GET", e))?;
    action.decode(bits)
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    let action = action(id)?;
    match action.encoding {
        Encoding::Acceleration => {
            let mut values = if switch(value)? {
                ACCELERATION_ON
            } else {
                ACCELERATION_OFF
            };
            return mouse(
                action.set,
                &mut values,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
            .map_err(|e| super::write_error("SPI_SETMOUSE", e));
        }
        Encoding::Record(_) | Encoding::MouseKeysField(_) => {
            let Source::Parameter(get) = action.get else {
                return Err("3: Structure without a getter".into());
            };
            let record = match action.encoding {
                Encoding::Record(record) => record,
                _ => mouse_record(0),
            };
            let mut words = record.load(SYSTEM_PARAMETERS_INFO_ACTION(get))?;
            record.get(words[1])?;
            words[1] &= record.stored;
            if let Encoding::MouseKeysField(field) = action.encoding {
                words[field] = word(value)?;
            } else {
                words[1] = record.put(words[1], switch(value)?);
            }
            return record
                .call(action.set, &mut words, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
                .map_err(|e| super::write_error("SPI_SET structure", e));
        }
        _ => {}
    }
    let (ui, pv) = action.params(value)?;
    if matches!(action.encoding, Encoding::Animation) {
        return animation(action.set, pv != 0, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
            .map(|_| ())
            .map_err(|e| super::write_error("SPI_SETANIMATION", e));
    }
    // The reference describes several pvParam values in the 0x1000 and 0x2000 ranges,
    // wheel routing and ClickLock time among them, as pointers. User32 takes them by
    // value, like the documented font smoothing type. A small integer is not a valid
    // address, so a system that did expect a pointer would refuse the call.
    // SAFETY: these specific SET actions take an integer value in pvParam
    // (not a pointer to a value) or ignore it. No address escapes the call.
    unsafe {
        SystemParametersInfoW(
            action.set,
            ui,
            Some(std::ptr::without_provenance_mut(pv as usize)),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| super::write_error("SPI_SET", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_actions_are_distinct_and_round_trip_without_writing() {
        let mut getters = std::collections::BTreeSet::new();
        let mut setters = std::collections::BTreeSet::new();
        for entry in catalog::entries().iter().filter(|e| {
            e.kind == "direct" && !e.id.starts_with("audio.") && !domain::is_power(e.id)
        }) {
            let id = entry.id;
            let act = action(id).unwrap();
            // Switches within one structure share a getter and a setter, never a bit.
            let bit = match act.encoding {
                Encoding::Record(record) => record.bit,
                Encoding::MouseKeysField(field) => 1 << (16 + field),
                _ => 0,
            };
            assert!(getters.insert((act.get, bit)), "shared getter for {id}");
            assert!(setters.insert((act.set.0, bit)), "shared setter for {id}");
            if matches!(
                act.encoding,
                Encoding::Record(_) | Encoding::MouseKeysField(_) | Encoding::Acceleration
            ) {
                assert!(act.params(&json!(true)).is_err(), "{id} is not a scalar");
                continue;
            }
            let (lo, hi) = if id == "mouse.lines" {
                (0, u32::MAX)
            } else {
                domain::numeric_bounds(id).unwrap_or((0, 1))
            };
            let states = match act.encoding {
                Encoding::Pair { off, on } => [off, on],
                _ => [lo, hi],
            };
            for bits in states {
                let v = act.decode(bits).unwrap();
                domain::validate_write(id, &v).unwrap();
                let (ui, pv) = act.params(&v).unwrap();
                assert_eq!(ui | pv, bits, "{id}");
                assert_eq!(ui & pv, 0, "{id}");
            }
        }
        assert_eq!((getters.len(), setters.len()), (84, 84));
        let getters: std::collections::BTreeSet<_> = getters
            .iter()
            .filter_map(|(source, _)| match source {
                Source::Parameter(get) => Some(*get),
                _ => None,
            })
            .collect();
        assert!(setters.iter().all(|(set, _)| !getters.contains(set)));
    }

    #[test]
    fn structure_switches_preserve_everything_else() {
        for (id, bit, available, momentary) in [
            ("accessibility.stickyKeys", 1, 2, 0xffff_0000_u32),
            ("accessibility.stickyShortcut", 4, 2, 0xffff_0000),
            ("accessibility.toggleKeys", 1, 2, 0),
            ("accessibility.toggleShortcut", 4, 2, 0),
            ("accessibility.filterKeys", 1, 2, 0),
            ("accessibility.filterShortcut", 4, 2, 0),
            ("accessibility.mouseKeys", 1, 2, 0xb300_0000),
            ("accessibility.mouseKeysShortcut", 4, 2, 0xb300_0000),
            ("accessibility.stickySound", 0x40, 2, 0xffff_0000),
            ("accessibility.stickyLock", 0x80, 2, 0xffff_0000),
            ("accessibility.stickyTwoKeysOff", 0x100, 2, 0xffff_0000),
            ("accessibility.stickyShortcutSound", 0x10, 2, 0xffff_0000),
            ("accessibility.toggleShortcutSound", 0x10, 2, 0),
            ("accessibility.filterClick", 0x40, 2, 0),
            ("accessibility.filterShortcutSound", 0x10, 2, 0),
            ("accessibility.mouseKeysShortcutSound", 0x10, 2, 0xb300_0000),
            ("accessibility.mouseKeysModifiers", 0x40, 2, 0xb300_0000),
            ("accessibility.mouseKeysNumLock", 0x80, 2, 0xb300_0000),
            ("accessibility.audioDescription", 1, 0, 0),
        ] {
            let Encoding::Record(record) = action(id).unwrap().encoding else {
                panic!("{id} is not a structure");
            };
            assert_eq!((record.bit, record.available), (bit, available), "{id}");
            assert_eq!(record.stored & momentary, 0, "{id}");
            let all = record.stored;
            assert_eq!(record.put(all, false), all & !bit, "{id}");
            assert_eq!(record.put(record.put(all, false), true), all, "{id}");
            assert_eq!(record.put(all | momentary, true), all, "{id}");
            assert_eq!(record.get(all), Ok(true), "{id}");
            assert_eq!(record.get(all & !bit), Ok(false), "{id}");
            if available != 0 {
                assert!(record.get(all & !available).is_err(), "{id}");
            }
        }
    }

    #[test]
    fn custom_states_are_never_reported_as_a_switch() {
        assert_eq!(acceleration([0, 0, 0]), Ok(false));
        assert_eq!(acceleration([6, 10, 1]), Ok(true));
        for values in [[6, 10, 0], [6, 10, 2], [4, 8, 1], [0, 0, 1]] {
            assert!(acceleration(values).is_err());
        }
        // 1 is hybrid routing for the wheel and standard smoothing for fonts.
        assert!(action("mouse.hoverScroll").unwrap().decode(1).is_err());
        assert_eq!(
            action("display.clearType").unwrap().decode(1),
            Ok(json!(false))
        );
        for bits in [0, 3, u32::MAX] {
            assert!(action("display.clearType").unwrap().decode(bits).is_err());
        }
    }

    /// Changes this account, then puts every value back. Requires a disposable
    /// account or VM and an explicit opt-in, so including ignored tests is still safe.
    #[test]
    #[ignore = "writes every setting on a disposable Windows account"]
    fn live_write_and_restore() {
        if std::env::var("RUSTDECK_DISPOSABLE_ACCOUNT").as_deref() != Ok("yes") {
            println!("Skipped. Set RUSTDECK_DISPOSABLE_ACCOUNT=yes on a disposable account.");
            return;
        }
        let mut failed = Vec::new();
        for entry in catalog::entries().iter().filter(|e| {
            e.kind == "direct" && !e.id.starts_with("audio.") && !domain::is_power(e.id)
        }) {
            let id = entry.id;
            let before = match read(id) {
                Ok(value) => value,
                Err(e) => {
                    println!("{id}: not readable, {e}");
                    continue;
                }
            };
            if domain::validate(id, &before).is_err() {
                println!("{id}: custom value {before}");
                continue;
            }
            let other = match (&before, domain::numeric_bounds(id)) {
                (Value::Bool(on), _) => json!(!on),
                (_, Some((lo, _))) if before != json!(lo + 1) => json!(lo + 1),
                (_, Some((lo, _))) => json!(lo),
                _ => json!({"mode":"lines","count":9}),
            };
            let changed = write(id, &other).and_then(|()| read(id));
            let restored = write(id, &before).and_then(|()| read(id));
            // Leave the remaining settings alone once one cannot be put back.
            assert_eq!(restored.as_ref(), Ok(&before), "{id} was not restored");
            if changed.as_ref() == Ok(&other) {
                println!("{id}: {before} -> {other} -> {before}");
            } else {
                println!("{id}: FAILED {before} -> {changed:?}");
                failed.push(id);
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    fn non_scalar_actions_use_their_special_call_paths() {
        let interval = action("mouse.doubleClickTime").unwrap();
        assert_eq!(interval.get, Source::DoubleClickTime);
        assert_eq!(interval.set, SPI_SETDOUBLECLICKTIME);
        assert!(matches!(interval.encoding, Encoding::Ui));

        // A scalar BOOL would pass the value round-trip but give User32 an invalid pointer.
        let animation = action("effects.windowAnimation").unwrap();
        assert_eq!(animation.get, Source::Parameter(SPI_GETANIMATION.0));
        assert_eq!(animation.set, SPI_SETANIMATION);
        assert!(matches!(animation.encoding, Encoding::Animation));
    }

    #[test]
    fn exact_spi_parameter_slots() {
        for (id, value, ui, pv) in [
            ("mouse.speed", json!(7), 0, 7),
            ("mouse.lines", json!({"mode":"page"}), u32::MAX, 0),
            ("mouse.lines", json!({"mode":"lines","count":0}), 0, 0),
            ("mouse.lines", json!({"mode":"lines","count":900}), 900, 0),
            ("mouse.chars", json!(u32::MAX), u32::MAX, 0),
            ("mouse.locate", json!(true), 0, 1),
            ("mouse.hideTyping", json!(false), 0, 0),
            ("keyboard.cues", json!(true), 0, 1),
            ("keyboard.delay", json!(3), 3, 0),
            ("keyboard.rate", json!(31), 31, 0),
            ("mouse.snap", json!(true), 1, 0),
            ("mouse.clickLock", json!(true), 0, 1),
            ("mouse.shadow", json!(true), 0, 1),
            ("mouse.hoverTime", json!(11), 11, 0),
            ("mouse.hoverWidth", json!(2), 2, 0),
            ("mouse.hoverHeight", json!(2), 2, 0),
            ("keyboard.preference", json!(true), 1, 0),
            ("accessibility.animations", json!(true), 0, 1),
            ("accessibility.showSounds", json!(true), 1, 0),
            ("accessibility.focusWidth", json!(2), 0, 2),
            ("accessibility.focusHeight", json!(2), 0, 2),
            ("accessibility.messageDuration", json!(6), 0, 6),
            ("effects.comboAnimation", json!(true), 0, 1),
            ("effects.smoothLists", json!(true), 0, 1),
            ("effects.menuAnimation", json!(true), 0, 1),
            ("effects.menuFade", json!(true), 0, 1),
            ("effects.selectionFade", json!(true), 0, 1),
            ("effects.tooltipAnimation", json!(true), 0, 1),
            ("effects.tooltipFade", json!(true), 0, 1),
            ("effects.menuDelay", json!(1), 1, 0),
            ("effects.dropShadow", json!(true), 0, 1),
            ("system.beep", json!(true), 1, 0),
            ("display.smoothing", json!(true), 1, 0),
            ("accessibility.caretWidth", json!(2), 0, 2),
            ("system.arrange", json!(true), 0, 1),
            ("system.dock", json!(true), 0, 1),
            ("system.dragRestore", json!(true), 0, 1),
            ("system.snapSize", json!(true), 0, 1),
            ("system.dragContent", json!(true), 1, 0),
            ("mouse.doubleClickTime", json!(450), 450, 0),
            ("mouse.trails", json!(4), 4, 0),
            ("display.clearTypeContrast", json!(1400), 0, 1400),
            ("system.hoverActivate", json!(true), 0, 1),
            ("system.hoverRaise", json!(true), 0, 1),
            ("system.hoverDelay", json!(500), 0, 500),
            ("system.flashCount", json!(3), 0, 3),
            ("effects.windowAnimation", json!(true), 0, 1),
            ("effects.iconWrap", json!(true), 1, 0),
            ("effects.flatMenus", json!(true), 0, 1),
            ("effects.rightMenus", json!(true), 1, 0),
            ("effects.hotTracking", json!(true), 0, 1),
            ("effects.gradientTitles", json!(true), 0, 1),
            ("mouse.swapButtons", json!(true), 1, 0),
            ("mouse.hoverScroll", json!(true), 0, 2),
            ("mouse.hoverScroll", json!(false), 0, 0),
            ("mouse.clickLockTime", json!(1200), 0, 1200),
            ("mouse.doubleClickWidth", json!(4), 4, 0),
            ("mouse.doubleClickHeight", json!(4), 4, 0),
            ("mouse.dragWidth", json!(4), 4, 0),
            ("mouse.dragHeight", json!(4), 4, 0),
            ("accessibility.hideBackgrounds", json!(true), 0, 1),
            ("display.clearType", json!(true), 0, 2),
            ("display.clearType", json!(false), 0, 1),
            ("display.subpixelRgb", json!(true), 0, 1),
            ("system.screenSaverDelay", json!(900), 900, 0),
            ("accessibility.touchFeedback", json!(2), 0, 2),
        ] {
            let action = action(id).unwrap();
            assert_eq!(action.params(&value).unwrap(), (ui, pv), "{id}");
            assert_eq!(action.decode(ui | pv), Ok(value));
        }
        assert!(
            action("keyboard.delay")
                .unwrap()
                .params(&json!(4294967296u64))
                .is_err()
        );
    }
}
