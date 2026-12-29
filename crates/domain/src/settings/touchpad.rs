use super::{Caution, Spec, choice, number, switch};
pub(super) const SETTINGS: &[Spec] = &[
    switch("touchpad.keepActive").caution(Caution::Input, false),
    switch("touchpad.feedback"),
    switch("touchpad.tap").caution(Caution::Input, false),
    switch("touchpad.tapDrag").caution(Caution::Input, false),
    switch("touchpad.twoTap").caution(Caution::Input, false),
    switch("touchpad.rightZone").caution(Caution::Input, false),
    switch("touchpad.acceleration"),
    switch("touchpad.scroll"),
    switch("touchpad.zoom"),
    switch("touchpad.reverse"),
    choice(
        "touchpad.sensitivity",
        &[
            ("Most sensitive", "بیشترین"),
            ("High", "زیاد"),
            ("Medium", "متوسط"),
            ("Low", "کم"),
            ("Least sensitive", "کمترین"),
        ],
    ),
    number("touchpad.speed", 1, 20),
    number("touchpad.feedbackStrength", 0, 100),
    number("touchpad.clickForce", 0, 100),
    // Zero keeps the size the manufacturer chose.
    number("touchpad.zoneWidth", 0, 100),
    number("touchpad.zoneHeight", 0, 100),
];
