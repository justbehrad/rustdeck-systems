//! Brightness policy belongs to the reviewed power scheme, not to an arbitrary monitor.
use super::{Spec, number};

pub(super) const SETTINGS: &[Spec] = &[
    number("power.brightnessPlugged", 0, 100).scoped(),
    number("power.brightnessBattery", 0, 100).scoped(),
];
