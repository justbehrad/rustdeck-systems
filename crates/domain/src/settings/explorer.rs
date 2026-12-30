//! File Explorer, the desktop and the taskbar, through the documented Shell functions.
use super::{Caution, Spec, choice, switch};

pub(super) const SETTINGS: &[Spec] = &[
    switch("explorer.showExtensions").caution(Caution::Protection, false),
    switch("explorer.showHidden"),
    switch("explorer.showProtected").caution(Caution::Protection, true),
    switch("explorer.singleClick"),
    switch("explorer.checkboxes"),
    switch("explorer.thumbnails"),
    switch("explorer.typeOverlay"),
    switch("explorer.infoTips"),
    switch("explorer.statusBar"),
    switch("explorer.colorNames"),
    switch("explorer.separateProcess"),
    switch("explorer.confirmRecycle").caution(Caution::Protection, false),
    switch("desktop.showIcons"),
    choice(
        "desktop.wallpaperFit",
        &[
            ("Fill", "پر کردن صفحه"),
            ("Fit", "متناسب با صفحه"),
            ("Stretch", "کشیدن"),
            ("Tile", "کاشی"),
            ("Center", "وسط"),
            ("Span", "گسترش روی همهٔ نمایشگرها"),
        ],
    ),
    choice(
        "desktop.slideshowInterval",
        &[
            ("1 minute", "۱ دقیقه"),
            ("10 minutes", "۱۰ دقیقه"),
            ("30 minutes", "۳۰ دقیقه"),
            ("1 hour", "۱ ساعت"),
            ("6 hours", "۶ ساعت"),
            ("1 day", "۱ روز"),
        ],
    ),
    switch("desktop.slideshowShuffle"),
    switch("taskbar.autoHide"),
];
