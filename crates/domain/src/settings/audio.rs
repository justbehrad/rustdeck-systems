//! Core Audio. Output volume and mute address one endpoint each. The microphone settings
//! follow the current default input, which their raw reading names.
use super::{Spec, number, switch};

pub(super) const SETTINGS: &[Spec] = &[number("audio.volume", 0, 100), switch("audio.mute")];
