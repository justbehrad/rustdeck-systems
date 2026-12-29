//! Wireless radios, through Windows.Devices.Radios.
use super::{Caution, Spec, switch};

pub(super) const SETTINGS: &[Spec] = &[
    switch("radio.wifi")
        .scoped()
        .caution(Caution::Connection, false),
    switch("radio.bluetooth")
        .scoped()
        .caution(Caution::Connection, false),
];
