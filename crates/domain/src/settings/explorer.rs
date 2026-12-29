//! File Explorer, the desktop and the taskbar, through the documented Shell functions.
use super::{Caution, Spec, switch};

pub(super) const SETTINGS: &[Spec] = &[
    switch("explorer.showExtensions").caution(Caution::Protection, false),
    switch("explorer.showHidden"),
    switch("explorer.checkboxes"),
    switch("explorer.thumbnails"),
    switch("explorer.typeOverlay"),
    switch("explorer.infoTips"),
    switch("explorer.statusBar"),
    switch("explorer.colorNames"),
    switch("explorer.separateProcess"),
    switch("explorer.confirmRecycle").caution(Caution::Protection, false),
    switch("desktop.showIcons"),
    switch("taskbar.autoHide"),
];
