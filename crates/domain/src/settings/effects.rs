//! Window and menu effects, through SystemParametersInfo.
use super::{Spec, number, switch};

pub(super) const SETTINGS: &[Spec] = &[
    switch("effects.comboAnimation"),
    switch("effects.smoothLists"),
    switch("effects.menuAnimation"),
    switch("effects.menuFade"),
    switch("effects.selectionFade"),
    switch("effects.tooltipAnimation"),
    switch("effects.tooltipFade"),
    number("effects.menuDelay", 0, 5000),
    switch("effects.dropShadow"),
    switch("effects.windowAnimation"),
    switch("effects.iconWrap"),
    switch("effects.flatMenus"),
    switch("effects.rightMenus"),
    switch("effects.hotTracking"),
    switch("effects.gradientTitles"),
];
