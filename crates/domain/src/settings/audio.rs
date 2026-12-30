//! Core Audio. Output volume and mute address one endpoint each. The microphone settings
//! follow the current default input, which their raw reading names.
use super::{Caution, Spec, number, switch};

pub(super) const SETTINGS: &[Spec] = &[
    number("audio.volume", 0, 100),
    switch("audio.mute"),
    number("microphone.volume", 0, 100).scoped(),
    switch("microphone.mute")
        .scoped()
        .caution(Caution::Microphone, false),
];
