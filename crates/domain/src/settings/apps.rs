use super::{Caution, Spec, choice, switch};
pub(super) const SETTINGS: &[Spec] = &[
    switch("gaming.mode"),
    switch("gaming.controller"),
    switch("typing.capitalize"),
    switch("typing.period"),
    switch("typing.autocorrect"),
    switch("typing.dictationKey"),
    switch("typing.multilingual"),
    switch("typing.keyBackground"),
    choice(
        "typing.keySize",
        &[("Small", "کوچک"), ("Medium", "متوسط"), ("Large", "بزرگ")],
    ),
    switch("autoplay.media").caution(Caution::Protection, true),
    switch("devices.usbErrors"),
    switch("devices.weakCharger"),
];
