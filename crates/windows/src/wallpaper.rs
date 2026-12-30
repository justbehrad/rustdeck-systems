//! How the desktop background is shown, through IDesktopWallpaper. Choosing a picture or a
//! folder stays in Windows, because a file path belongs neither in a profile nor in a log.
//! <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper>
use crate::{Reading, custom, error, switch, word, write_error};
use serde_json::{Value, json};
use windows::Win32::{
    System::Com::{CLSCTX_ALL, CoCreateInstance},
    UI::Shell::{
        DESKTOP_SLIDESHOW_OPTIONS, DESKTOP_WALLPAPER_POSITION, DSO_SHUFFLEIMAGES, DSS_SLIDESHOW,
        DWPOS_CENTER, DWPOS_FILL, DWPOS_FIT, DWPOS_SPAN, DWPOS_STRETCH, DWPOS_TILE,
        DesktopWallpaper, IDesktopWallpaper,
    },
};

/// In the order Windows Settings lists them.
const POSITIONS: [DESKTOP_WALLPAPER_POSITION; 6] = [
    DWPOS_FILL,
    DWPOS_FIT,
    DWPOS_STRETCH,
    DWPOS_TILE,
    DWPOS_CENTER,
    DWPOS_SPAN,
];
/// Milliseconds: 1, 10 and 30 minutes, 1 and 6 hours, 1 day.
const INTERVALS: [u32; 6] = [
    60_000, 600_000, 1_800_000, 3_600_000, 21_600_000, 86_400_000,
];

fn desktop() -> Result<IDesktopWallpaper, String> {
    // SAFETY: WindowsProvider initialized COM on this thread. The object needs no arguments.
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
        .map_err(|e| error("Desktop background", e))
}

/// Shuffle and interval, only while a slide show is the background.
fn slides(desktop: &IDesktopWallpaper) -> Result<(DESKTOP_SLIDESHOW_OPTIONS, u32), String> {
    let (mut options, mut tick) = (DESKTOP_SLIDESHOW_OPTIONS(0), 0);
    // SAFETY: both outputs are live for these synchronous calls.
    unsafe {
        let status = desktop
            .GetStatus()
            .map_err(|e| error("Slide show status", e))?;
        if status.0 & DSS_SLIDESHOW.0 == 0 {
            return Err(
                "3: The desktop background is no slide show. Choose one in Windows.".into(),
            );
        }
        desktop
            .GetSlideshowOptions(&mut options, &mut tick)
            .map_err(|e| error("Slide show options", e))?;
    }
    if options.0 & !DSO_SHUFFLEIMAGES.0 != 0 {
        return Err(custom());
    }
    Ok((options, tick))
}

fn position_of(value: u32, list: &[u32]) -> Result<Value, String> {
    list.iter()
        .position(|n| *n == value)
        .map(|n| json!(n))
        .ok_or_else(custom)
}
fn fits() -> [u32; 6] {
    POSITIONS.map(|p| p.0 as u32)
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    let desktop = desktop()?;
    Ok(match id {
        "desktop.wallpaperFit" => {
            // SAFETY: a getter without arguments on a live interface.
            let now = unsafe { desktop.GetPosition() }.map_err(|e| error("Background fit", e))?;
            position_of(now.0 as u32, &fits())?
        }
        "desktop.slideshowInterval" => position_of(slides(&desktop)?.1, &INTERVALS)?,
        "desktop.slideshowShuffle" => json!(slides(&desktop)?.0 == DSO_SHUFFLEIMAGES),
        _ => return Err("2: Unknown background setting.".into()),
    }
    .into())
}

pub(super) fn write(id: &str, value: &Value) -> Result<(), String> {
    domain::validate(id, value)?;
    let desktop = desktop()?;
    if id == "desktop.wallpaperFit" {
        let fit = POSITIONS[word(value)? as usize];
        // SAFETY: a plain enumeration value on a live interface.
        return unsafe { desktop.SetPosition(fit) }.map_err(|e| write_error("Background fit", e));
    }
    // One call sets both options, so the other one is passed back as it is.
    let (mut options, mut tick) = slides(&desktop)?;
    match id {
        "desktop.slideshowInterval" => tick = INTERVALS[word(value)? as usize],
        "desktop.slideshowShuffle" => {
            options = if switch(value)? {
                DSO_SHUFFLEIMAGES
            } else {
                DESKTOP_SLIDESHOW_OPTIONS(0)
            }
        }
        _ => return Err("2: Unknown background setting.".into()),
    }
    // SAFETY: plain values on a live interface.
    unsafe { desktop.SetSlideshowOptions(options, tick) }
        .map_err(|e| write_error("Slide show options", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_offered_position_and_interval_has_one_native_value() {
        for (id, list) in [
            ("desktop.wallpaperFit", fits()),
            ("desktop.slideshowInterval", INTERVALS),
        ] {
            let labels = domain::choices(id).unwrap();
            assert_eq!(labels.len(), list.len(), "{id}");
            for (n, native) in list.iter().enumerate() {
                assert_eq!(position_of(*native, &list), Ok(json!(n)), "{id}");
            }
            assert!(position_of(12_345, &list).is_err(), "{id}");
        }
        assert_eq!(position_of(4, &fits()), Ok(json!(0)), "fill comes first");
        assert!(write("desktop.wallpaperFit", &json!(6)).is_err());
    }
}
