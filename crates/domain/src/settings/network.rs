//! User LAN auto detection only. Both directions require review.
use super::{Caution, Spec, switch};
pub(super) const SETTINGS: &[Spec] = &[switch("proxy.autoDetect")
    .scoped()
    .caution(Caution::Proxy, true)];
