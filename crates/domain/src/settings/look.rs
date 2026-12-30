//! Colors, Start and the taskbar, through account values from Microsoft's settings reference.
use super::{Label, Spec, choice, switch};

const COMBINE: &[Label] = &[
    ("Always", "همیشه"),
    ("When taskbar is full", "وقتی نوار وظیفه پر است"),
    ("Never", "هرگز"),
];

pub(super) const SETTINGS: &[Spec] = &[
    switch("theme.appsDark"),
    switch("theme.systemDark"),
    switch("theme.transparent"),
    switch("theme.titleAccent"),
    switch("theme.taskbarAccent"),
    switch("theme.autoAccent"),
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
    switch("start.recentApps"),
    switch("start.recentFiles"),
    choice("taskbar.alignment", &[("Left", "چپ"), ("Center", "وسط")]),
    choice("taskbar.combine", COMBINE),
    switch("taskbar.taskView"),
    switch("taskbar.searchHover"),
    switch("taskbar.badges"),
    switch("taskbar.flashing"),
    switch("taskbar.shareWindow"),
    switch("taskbar.showDesktop"),
    switch("taskbar.allDisplays"),
    choice(
        "taskbar.otherDisplays",
        &[
            ("All taskbars", "همهٔ نوارهای وظیفه"),
            (
                "Main taskbar and taskbar where window is open",
                "نوار اصلی و نوار نمایشگری که پنجره در آن باز است",
            ),
            (
                "Taskbar where window is open",
                "فقط نوار نمایشگری که پنجره در آن باز است",
            ),
        ],
    ),
    choice("taskbar.combineOther", COMBINE),
];
