//! Fixed Windows account preferences. Only existing, restorable values are editable.
use super::{Entry, Stored};
pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        id: "theme.appsDark",
        key: r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        name: "AppsUseLightTheme",
        stored: Stored::Inverted,
        area: r"ImmersiveColorSet",
    },
    Entry {
        id: "theme.systemDark",
        key: r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        name: "SystemUsesLightTheme",
        stored: Stored::Inverted,
        area: r"ImmersiveColorSet",
    },
    Entry {
        id: "theme.transparent",
        key: r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        name: "EnableTransparency",
        stored: Stored::On,
        area: r"ImmersiveColorSet",
    },
    Entry {
        id: "theme.titleAccent",
        key: r"Software\Microsoft\Windows\DWM",
        name: "ColorPrevalence",
        stored: Stored::On,
        area: r"ImmersiveColorSet",
    },
    Entry {
        id: "start.layout",
        key: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        name: "Start_Layout",
        stored: Stored::Words(&[0, 1, 2]),
        area: r"TraySettings",
    },
    Entry {
        id: "start.recommendations",
        key: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        name: "Start_IrisRecommendations",
        stored: Stored::On,
        area: r"TraySettings",
    },
    Entry {
        id: "start.allPins",
        key: r"Software\Microsoft\Windows\CurrentVersion\Start",
        name: "ShowAllPinsList",
        stored: Stored::On,
        area: r"TraySettings",
    },
];
