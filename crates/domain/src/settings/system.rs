//! Window arrangement, sounds, text and the screen saver, through SystemParametersInfo.
use super::{Spec, number, switch};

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
    number("system.screenSaverDelay", 0, 599_940),
    switch("display.smoothing"),
    switch("display.clearType"),
    switch("display.subpixelRgb"),
    number("display.clearTypeContrast", 1000, 2200),
];
