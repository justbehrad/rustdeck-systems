//! The blink time of the text cursor. SetCaretBlinkTime changes the running session only,
//! so the value Windows loads at sign-in is stored as well, like the keyboard control panel.
//! <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setcaretblinktime>
//! <https://learn.microsoft.com/previous-versions/windows/it-pro/windows-server-2003/cc757455(v=ws.10)>
use crate::{custom, registry, word};
use serde_json::{Value, json};
use windows::{
    Win32::UI::WindowsAndMessaging::{GetCaretBlinkTime, SetCaretBlinkTime},
    core::Error,
};

const KEY: &str = r"Control Panel\Desktop";
const NAME: &str = "CursorBlinkRate";
/// Windows uses the largest DWORD in the session and -1 in the stored text.
const NEVER: u32 = u32::MAX;

fn parse(text: &str) -> Option<u32> {
    if text == "-1" {
        return Some(NEVER);
    }
    text.parse().ok().filter(|n| *n != 0 && *n != NEVER)
}
fn show(time: u32) -> String {
    if time == NEVER {
        "-1".into()
    } else {
        time.to_string()
    }
}
/// Zero means that the cursor does not blink. Both places must agree, or an undo could
/// only restore one of them.
fn agree(session: u32, saved: Option<u32>) -> Result<u32, String> {
    match saved {
        Some(saved) if saved == session => Ok(if session == NEVER { 0 } else { session }),
        Some(_) => Err(
            "3: The blink time was changed for this session only. Set it in Windows first.".into(),
        ),
        None => Err(custom()),
    }
}

pub(super) fn read() -> Result<Value, String> {
    // SAFETY: the documented getter has no parameters. Zero reports a failure.
    let session = unsafe { GetCaretBlinkTime() };
    if session == 0 {
        return Err(crate::error("GetCaretBlinkTime", Error::from_thread()));
    }
    let saved = registry::text(KEY, NAME)?;
    agree(session, saved.as_deref().and_then(parse)).map(|n| json!(n))
}

pub(super) fn write(value: &Value) -> Result<(), String> {
    let time = match word(value)? {
        0 => NEVER,
        n => n,
    };
    read()?;
    // SAFETY: a plain number for the whole session. No pointer is involved.
    unsafe { SetCaretBlinkTime(time) }.map_err(|e| crate::write_error("SetCaretBlinkTime", e))?;
    registry::set_text(KEY, NAME, &show(time))
        .map_err(|e| format!("5: Changed for this session, but Windows did not save it. {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_cursor_that_never_blinks_is_zero_and_both_places_must_agree() {
        for time in [200, 530, 1200, NEVER] {
            assert_eq!(parse(&show(time)), Some(time));
        }
        assert_eq!(agree(NEVER, parse("-1")), Ok(0));
        assert_eq!(agree(530, parse("530")), Ok(530));
        assert!(agree(700, parse("530")).unwrap_err().starts_with("3:"));
        assert!(agree(530, None).is_err());
        for text in ["", "0", "fast", "-2", "4294967295"] {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}
