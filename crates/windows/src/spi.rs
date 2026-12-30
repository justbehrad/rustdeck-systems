//! SystemParametersInfoW actions have different conventions even for scalars.
//! See https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow
mod caret;
mod contrast;
mod sentry;

use crate::{Reading, custom, switch, word};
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
    /// A numeric field of such a structure, by DWORD position, in multiples of a unit.
    Field {
        record: Record,
        position: usize,
        unit: u32,
    },
    /// All of these bits of a shared pvParam value. The others stay as they are.
    Bits(u32),
    /// Structures with pointers and the blink time have modules of their own.
    Contrast(HIGHCONTRASTW_FLAGS),
    Sentry(sentry::Part),
    Caret,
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
    assert!(size_of::<ACCESSTIMEOUT>() == 3 * 4);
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
    Encoding::Record(filter_record(bit))
}
const fn filter_record(bit: u32) -> Record {
    Record {
        words: 6,
        bit,
        stored: 0x7f,
        available: FKF_AVAILABLE,
    }
}
const fn filter_time(position: usize) -> Encoding {
    Encoding::Field {
        record: filter_record(0),
        position,
        unit: 1,
    }
}
const FILTER_BOUNCE: usize = 5;
const fn timeout_record(bit: u32) -> Record {
    // ACCESSTIMEOUT reports no availability bit.
    Record {
        words: 3,
        bit,
        stored: 3,
        available: 0,
    }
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

const fn mouse_keys_field(position: usize) -> Encoding {
    Encoding::Field {
        record: mouse_record(0),
        position,
        unit: 1,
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
    Caret,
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
        "system.arrange" => (SPI_GETWINARRANGING, SPI_SETWINARRANGING, UiBool),
        "system.dock" => (SPI_GETDOCKMOVING, SPI_SETDOCKMOVING, UiBool),
        "system.dragRestore" => (SPI_GETDRAGFROMMAXIMIZE, SPI_SETDRAGFROMMAXIMIZE, UiBool),
        "system.snapSize" => (SPI_GETSNAPSIZING, SPI_SETSNAPSIZING, UiBool),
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
        "accessibility.mouseKeysSpeed" => (SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS, mouse_keys_field(2)),
        "accessibility.mouseKeysRamp" => (SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS, mouse_keys_field(3)),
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
        // One action reads and writes the size of an icon cell.
        "effects.iconSpacingX" => (SPI_ICONHORIZONTALSPACING, SPI_ICONHORIZONTALSPACING, Ui),
        "effects.iconSpacingY" => (SPI_ICONVERTICALSPACING, SPI_ICONVERTICALSPACING, Ui),
        "system.screenSaver" => (SPI_GETSCREENSAVEACTIVE, SPI_SETSCREENSAVEACTIVE, UiBool),
        "system.screenSaverLock" => (SPI_GETSCREENSAVESECURE, SPI_SETSCREENSAVESECURE, UiBool),
        "system.ignoreSimulatedInput" => (
            SPI_GETBLOCKSENDINPUTRESETS,
            SPI_SETBLOCKSENDINPUTRESETS,
            UiBool,
        ),
        "system.hungAppTime" => (SPI_GETHUNGAPPTIMEOUT, SPI_SETHUNGAPPTIMEOUT, Ui),
        "system.closeAppTime" => (SPI_GETWAITTOKILLTIMEOUT, SPI_SETWAITTOKILLTIMEOUT, Ui),
        "system.focusProtection" => (
            SPI_GETFOREGROUNDLOCKTIMEOUT,
            SPI_SETFOREGROUNDLOCKTIMEOUT,
            Pv,
        ),
        "system.borderWidth" => (SPI_GETBORDER, SPI_SETBORDER, Ui),
        "keyboard.perWindowInput" => (
            SPI_GETTHREADLOCALINPUTSETTINGS,
            SPI_SETTHREADLOCALINPUTSETTINGS,
            Bool,
        ),
        "keyboard.languageBar" => (SPI_GETSYSTEMLANGUAGEBAR, SPI_SETSYSTEMLANGUAGEBAR, Bool),
        "pen.visualEffects" => (
            SPI_GETPENVISUALIZATION,
            SPI_SETPENVISUALIZATION,
            Bits(PENVISUALIZATION_TAP | PENVISUALIZATION_DOUBLETAP),
        ),
        "pen.cursor" => (
            SPI_GETPENVISUALIZATION,
            SPI_SETPENVISUALIZATION,
            Bits(PENVISUALIZATION_CURSOR),
        ),
        "accessibility.gestureFeedback" => (
            SPI_GETGESTUREVISUALIZATION,
            SPI_SETGESTUREVISUALIZATION,
            Bits(GESTUREVISUALIZATION_ON),
        ),
        "accessibility.slowKeysTime" => (SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, filter_time(2)),
        "accessibility.repeatKeysDelay" => (SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, filter_time(3)),
        "accessibility.repeatKeysRate" => (SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, filter_time(4)),
        "accessibility.bounceKeysTime" => (
            SPI_GETFILTERKEYS,
            SPI_SETFILTERKEYS,
            filter_time(FILTER_BOUNCE),
        ),
        "accessibility.timeout" => (
            SPI_GETACCESSTIMEOUT,
            SPI_SETACCESSTIMEOUT,
            Record(timeout_record(
                windows::Win32::System::SystemServices::ATF_TIMEOUTON.0,
            )),
        ),
        "accessibility.timeoutSound" => (
            SPI_GETACCESSTIMEOUT,
            SPI_SETACCESSTIMEOUT,
            Record(timeout_record(
                windows::Win32::System::SystemServices::ATF_ONOFFFEEDBACK.0,
            )),
        ),
        "accessibility.timeoutMinutes" => (
            SPI_GETACCESSTIMEOUT,
            SPI_SETACCESSTIMEOUT,
            Field {
                record: timeout_record(0),
                position: 2,
                unit: 60_000,
            },
        ),
        "accessibility.visualAlert" => (
            SPI_GETSOUNDSENTRY,
            SPI_SETSOUNDSENTRY,
            Sentry(sentry::Part::On),
        ),
        "accessibility.visualAlertStyle" => (
            SPI_GETSOUNDSENTRY,
            SPI_SETSOUNDSENTRY,
            Sentry(sentry::Part::Style),
        ),
        "accessibility.contrast" => (
            SPI_GETHIGHCONTRAST,
            SPI_SETHIGHCONTRAST,
            Contrast(HCF_HIGHCONTRASTON),
        ),
        "accessibility.contrastShortcut" => (
            SPI_GETHIGHCONTRAST,
            SPI_SETHIGHCONTRAST,
            Contrast(HCF_HOTKEYACTIVE),
        ),
        "accessibility.contrastConfirm" => (
            SPI_GETHIGHCONTRAST,
            SPI_SETHIGHCONTRAST,
            Contrast(HCF_CONFIRMHOTKEY),
        ),
        "accessibility.contrastSound" => (
            SPI_GETHIGHCONTRAST,
            SPI_SETHIGHCONTRAST,
            Contrast(HCF_HOTKEYSOUND),
        ),
        "accessibility.caretBlink" => {
            return Ok(Action {
                get: Source::Caret,
                set: SYSTEM_PARAMETERS_INFO_ACTION(0),
                encoding: Caret,
            });
        }
        _ => return Err("3: Unknown SPI action".into()),
    };
    Ok(Action {
        get: Source::Parameter(get.0),
        set,
        encoding,
    })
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

/// Bounce keys and the slow and repeat keys exclude each other. Windows rejects a mixture,
/// so a time that is not in use cannot be read or changed here.
fn in_use(op: SYSTEM_PARAMETERS_INFO_ACTION, words: &[u32], position: usize) -> Result<(), String> {
    if op != SPI_GETFILTERKEYS {
        return Ok(());
    }
    match (words[FILTER_BOUNCE] != 0, position == FILTER_BOUNCE) {
        (true, false) => Err(
            "3: Bounce keys is in use instead of slow and repeat keys, so Windows ignores this time."
                .into(),
        ),
        (false, true) => {
            Err("3: Slow and repeat keys are in use. Turn on bounce keys in Windows first.".into())
        }
        _ => Ok(()),
    }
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
            Encoding::Ui | Encoding::Pv => json!(bits),
            // A shared value can hold a part of the bits. That is not one of our states.
            Encoding::Bits(mask) if bits & mask == mask => json!(true),
            Encoding::Bits(mask) if bits & mask == 0 => json!(false),
            Encoding::Bits(_) => return Err(custom()),
            // Another program may store a time that is no whole number of units.
            Encoding::Field { unit, .. } if bits.is_multiple_of(unit) => json!(bits / unit),
            Encoding::Field { .. } => return Err(custom()),
            _ => return Err("3: Not a scalar parameter".into()),
        })
    }

    fn params(&self, value: &Value) -> Result<(u32, u32), String> {
        Ok(match self.encoding {
            Encoding::Pair { off, on } => (0, if switch(value)? { on } else { off }),
            Encoding::Bool | Encoding::Animation => (0, u32::from(switch(value)?)),
            Encoding::UiBool => (u32::from(switch(value)?), 0),
            Encoding::Pv => (0, word(value)?),
            Encoding::Ui => (word(value)?, 0),
            Encoding::Lines if value["mode"] == "page" => (u32::MAX, 0),
            Encoding::Lines => (word(&value["count"])?, 0),
            _ => return Err("3: Not a scalar parameter".into()),
        })
    }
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

pub(super) fn read(id: &str) -> Result<Reading, String> {
    value(id).map(Reading::from)
}

fn value(id: &str) -> Result<Value, String> {
    let action = action(id)?;
    let get = match action.get {
        Source::Parameter(get) => SYSTEM_PARAMETERS_INFO_ACTION(get),
        // SAFETY: the documented getter has no parameters or resource lifetimes.
        Source::DoubleClickTime => return Ok(json!(unsafe { GetDoubleClickTime() })),
        Source::Caret => return caret::read(),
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
        Encoding::Field {
            record, position, ..
        } => {
            let words = record.load(get)?;
            record.get(words[1])?;
            in_use(get, &words, position)?;
            return action.decode(words[position]);
        }
        Encoding::Contrast(flag) => return contrast::read(flag).map(Value::Bool),
        Encoding::Sentry(part) => return sentry::read(part),
        _ => {}
    }
    let bits = scalar(get)?;
    if get == SPI_GETSCREENSAVEACTIVE && scalar(SPI_GETSCREENSAVETIMEOUT)? == 0 {
        // Without a wait time Windows accepts the switch and stays inactive.
        return Err("3: Set a screen saver wait time first.".into());
    }
    action.decode(bits)
}

/// One four-byte INT, UINT or BOOL. Animation effects use a structure for the same purpose.
fn scalar(get: SYSTEM_PARAMETERS_INFO_ACTION) -> Result<u32, String> {
    if get == SPI_GETANIMATION {
        return animation(get, false, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
            .map(u32::from)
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
    Ok(bits)
}

/// Windows does not place icons closer than their own size.
fn smallest(id: &str, spacing: u32) -> Result<(), String> {
    let size = match id {
        "effects.iconSpacingX" => SM_CXICON,
        "effects.iconSpacingY" => SM_CYICON,
        _ => return Ok(()),
    };
    // SAFETY: a documented metric index without pointers.
    let size = unsafe { GetSystemMetrics(size) };
    if i64::from(spacing) < i64::from(size) {
        return Err(format!(
            "3: Icons are {size} pixels wide at this scale. Choose at least that much."
        ));
    }
    Ok(())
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
        Encoding::Record(record) | Encoding::Field { record, .. } => {
            let Source::Parameter(get) = action.get else {
                return Err("3: Structure without a getter".into());
            };
            let get = SYSTEM_PARAMETERS_INFO_ACTION(get);
            let mut words = record.load(get)?;
            record.get(words[1])?;
            words[1] &= record.stored;
            if let Encoding::Field { position, unit, .. } = action.encoding {
                in_use(get, &words, position)?;
                words[position] = word(value)?
                    .checked_mul(unit)
                    .ok_or("2: The time is too long.")?;
            } else {
                words[1] = record.put(words[1], switch(value)?);
            }
            return record
                .call(action.set, &mut words, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
                .map_err(|e| super::write_error("SPI_SET structure", e));
        }
        Encoding::Contrast(flag) => return contrast::write(flag, switch(value)?),
        Encoding::Sentry(part) => return sentry::write(part, value),
        Encoding::Caret => return caret::write(value),
        _ => {}
    }
    let (ui, pv) =
        if let (Encoding::Bits(mask), Source::Parameter(get)) = (&action.encoding, action.get) {
            let others = scalar(SYSTEM_PARAMETERS_INFO_ACTION(get))? & !mask;
            (
                0,
                if switch(value)? {
                    others | mask
                } else {
                    others
                },
            )
        } else {
            action.params(value)?
        };
    smallest(id, ui)?;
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

    /// Every identifier without a module of its own must be defined here.
    fn ours() -> impl Iterator<Item = &'static domain::settings::Spec> {
        domain::settings::all().filter(|spec| {
            !spec.id.starts_with("audio.")
                && std::ptr::fn_addr_eq(crate::adapter(spec.id).0, read as crate::Read)
        })
    }
    #[test]
    fn catalog_actions_are_distinct_and_round_trip_without_writing() {
        let mut getters = std::collections::BTreeSet::new();
        let mut setters = std::collections::BTreeSet::new();
        for entry in ours() {
            let id = entry.id;
            let act = action(id).unwrap();
            // Switches within one structure share a getter and a setter, never a bit.
            let bit = match act.encoding {
                Encoding::Record(record) => record.bit,
                Encoding::Field { position, .. } => 1 << (16 + position),
                Encoding::Bits(mask) => mask,
                Encoding::Contrast(flag) => flag.0,
                Encoding::Sentry(sentry::Part::On) => 1,
                Encoding::Sentry(sentry::Part::Style) => 2,
                _ => 0,
            };
            assert!(getters.insert((act.get, bit)), "shared getter for {id}");
            assert!(setters.insert((act.set.0, bit)), "shared setter for {id}");
            if !matches!(
                act.encoding,
                Encoding::Ui
                    | Encoding::Pv
                    | Encoding::Bool
                    | Encoding::UiBool
                    | Encoding::Lines
                    | Encoding::Animation
                    | Encoding::Pair { .. }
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
        assert_eq!(
            (getters.len(), setters.len()),
            (ours().count(), ours().count())
        );
        let getters: std::collections::BTreeSet<_> = getters
            .iter()
            .filter_map(|(source, _)| match source {
                Source::Parameter(get) => Some(*get),
                _ => None,
            })
            .collect();
        // Icon spacing is the only documented action that reads and writes.
        let both = [SPI_ICONHORIZONTALSPACING.0, SPI_ICONVERTICALSPACING.0];
        assert!(
            setters
                .iter()
                .all(|(set, _)| !getters.contains(set) || both.contains(set))
        );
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
            ("accessibility.timeout", 1, 0, 0),
            ("accessibility.timeoutSound", 2, 0, 0),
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
    fn key_times_are_only_offered_while_windows_uses_them() {
        // Size, flags, wait, delay, repeat, bounce.
        let slow = [24, 126, 1000, 1000, 500, 0];
        let bounce = [24, 126, 0, 0, 0, 700];
        for position in [2, 3, 4] {
            assert!(in_use(SPI_GETFILTERKEYS, &slow, position).is_ok());
            assert!(in_use(SPI_GETFILTERKEYS, &bounce, position).is_err());
        }
        assert!(in_use(SPI_GETFILTERKEYS, &slow, FILTER_BOUNCE).is_err());
        assert!(in_use(SPI_GETFILTERKEYS, &bounce, FILTER_BOUNCE).is_ok());
        assert!(in_use(SPI_GETMOUSEKEYS, &[28, 2, 80, 3000, 0, 0, 0], 2).is_ok());
    }

    #[test]
    fn shared_bits_and_partial_units_are_never_rounded() {
        let pen = action("pen.visualEffects").unwrap();
        assert_eq!(pen.decode(0x23), Ok(json!(true)));
        assert_eq!(pen.decode(0x20), Ok(json!(false)));
        assert!(pen.decode(0x21).is_err(), "only one of two effects");
        assert_eq!(action("pen.cursor").unwrap().decode(1), Ok(json!(false)));
        let gestures = action("accessibility.gestureFeedback").unwrap();
        assert_eq!(gestures.decode(31), Ok(json!(true)));
        assert!(gestures.decode(15).is_err());
        let minutes = action("accessibility.timeoutMinutes").unwrap();
        assert_eq!(minutes.decode(300_000), Ok(json!(5)));
        assert!(minutes.decode(90_000).is_err());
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
            ("system.arrange", json!(true), 1, 0),
            ("system.dock", json!(true), 1, 0),
            ("system.dragRestore", json!(true), 1, 0),
            ("system.snapSize", json!(true), 1, 0),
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
            // Tried both ways on Windows build 26100. The other place is ignored or refused.
            ("effects.iconSpacingX", json!(90), 90, 0),
            ("effects.iconSpacingY", json!(95), 95, 0),
            ("system.screenSaver", json!(true), 1, 0),
            ("system.screenSaverLock", json!(true), 1, 0),
            ("system.ignoreSimulatedInput", json!(true), 1, 0),
            ("system.hungAppTime", json!(6000), 6000, 0),
            ("system.closeAppTime", json!(15000), 15000, 0),
            ("system.focusProtection", json!(1234), 0, 1234),
            ("system.borderWidth", json!(3), 3, 0),
            ("keyboard.perWindowInput", json!(true), 0, 1),
            ("keyboard.languageBar", json!(true), 0, 1),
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
