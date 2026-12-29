//! Mouse and keyboard, through SystemParametersInfo.
use super::{Caution, Kind, Spec, choice, number, spec, switch};

pub(super) const SETTINGS: &[Spec] = &[
    number("mouse.speed", 1, 20),
    switch("mouse.precision"),
    switch("mouse.swapButtons").caution(Caution::Input, true),
    switch("mouse.locate"),
    switch("mouse.hideTyping"),
    spec("mouse.lines", Kind::Lines),
    number("mouse.chars", 0, u32::MAX),
    switch("mouse.hoverScroll"),
    number("mouse.doubleClickTime", 100, 5000),
    number("mouse.doubleClickWidth", 1, 128),
    number("mouse.doubleClickHeight", 1, 128),
    number("mouse.dragWidth", 1, 128),
    number("mouse.dragHeight", 1, 128),
    switch("mouse.snap"),
    switch("mouse.clickLock"),
    number("mouse.clickLockTime", 200, 2200),
    switch("mouse.shadow"),
    number("mouse.trails", 0, 7),
    number("mouse.hoverTime", 10, 5000),
    number("mouse.hoverWidth", 1, 128),
    number("mouse.hoverHeight", 1, 128),
    choice(
        "keyboard.delay",
        &[
            ("0 · Shortest", "۰ · کوتاه‌ترین"),
            ("1 · Short", "۱ · کوتاه"),
            ("2 · Long", "۲ · بلند"),
            ("3 · Longest", "۳ · بلندترین"),
        ],
    ),
    number("keyboard.rate", 0, 31),
    switch("keyboard.cues"),
    switch("keyboard.preference"),
];
