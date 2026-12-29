use super::{Spec, choice, switch};
pub(super) const SETTINGS: &[Spec] = &[
    switch("theme.appsDark"),
    switch("theme.systemDark"),
    switch("theme.transparent"),
    switch("theme.titleAccent"),
    choice(
        "start.layout",
        &[
            ("Default", "پیش‌فرض"),
            ("More pins", "سنجاق بیشتر"),
            ("More recommendations", "پیشنهاد بیشتر"),
        ],
    ),
    switch("start.recommendations"),
    switch("start.allPins"),
];
