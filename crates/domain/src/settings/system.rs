//! Window arrangement, sounds, text and the screen saver, through SystemParametersInfo.
use super::{Caution, Spec, number, switch};

pub(super) const SETTINGS: &[Spec] = &[
    switch("system.beep"),
    switch("system.arrange"),
    switch("system.dock"),
    switch("system.dragRestore"),
    switch("system.snapSize"),
    switch("system.dragContent"),
    switch("system.hoverActivate"),
    switch("system.hoverRaise"),
    number("system.hoverDelay", 0, 5000),
    number("system.flashCount", 1, 10),
    number("system.focusProtection", 0, 600_000),
    number("system.borderWidth", 1, 20),
    number("system.hungAppTime", 1000, 60_000),
    number("system.closeAppTime", 1000, 120_000),
    switch("system.screenSaver"),
    number("system.screenSaverDelay", 0, 599_940),
    switch("system.screenSaverLock").caution(Caution::Protection, false),
    switch("system.ignoreSimulatedInput"),
    switch("display.smoothing"),
    switch("display.clearType"),
    switch("display.subpixelRgb"),
    number("display.clearTypeContrast", 1000, 2200),
];
