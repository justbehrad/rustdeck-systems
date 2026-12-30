//! Which proxy the LAN settings of the user choose. The addresses stay in Windows. Every
//! change can cut the connection or route it differently, so both directions require review.
use super::{Caution, Spec, switch};

const fn way(id: &'static str) -> Spec {
    switch(id).scoped().caution(Caution::Proxy, true)
}

pub(super) const SETTINGS: &[Spec] = &[
    way("proxy.autoDetect"),
    way("proxy.server"),
    way("proxy.script"),
];
