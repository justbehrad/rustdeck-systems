//! Settings of the active power plan. The raw reading names the plan.
use super::{Spec, number};

pub(super) const SETTINGS: &[Spec] = &[
    number("power.screenOffPlugged", 0, 86_400).scoped(),
    number("power.screenOffBattery", 0, 86_400).scoped(),
    number("power.sleepPlugged", 0, 86_400).scoped(),
    number("power.sleepBattery", 0, 86_400).scoped(),
];
