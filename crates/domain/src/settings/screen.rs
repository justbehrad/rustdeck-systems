//! Brightness belongs to one identified display, a brightness policy to the reviewed power scheme.
use super::{Spec, number};

pub(super) const SETTINGS: &[Spec] = &[
    number("screen.brightness", 0, 100).scoped(),
    number("power.brightnessPlugged", 0, 100).scoped(),
    number("power.brightnessBattery", 0, 100).scoped(),
];
