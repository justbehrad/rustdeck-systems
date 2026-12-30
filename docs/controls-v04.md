# Direct controls for v0.4.0

Evidence for every control Team B adds after v0.3.0 (`24be15e`, 181 direct controls). [Coverage](coverage.md) lists all controls and is generated. This page explains where the new ones come from, what was tried on Windows, and what was left out.

## Rules that hold for every row

- **Source** · A Microsoft page describes the function or value. Where the page and Windows disagree, the table says what Windows does.
- **Scope** · The signed-in account. No elevation, no policy, no machine-wide value. A setting that belongs to a power plan, locale or device names that owner in its raw reading, and a changed owner blocks the write and the undo.
- **Read** · The value Windows reports now. Missing, partial or unknown data is shown as unavailable with a reason, never as a default.
- **Write** · Only through a reviewed draft or a confirmed console command. The engine reads again before writing and compares afterwards.
- **Undo** · The previous value is written back through the same function. Structures are read in full and returned with one field changed.
- **Tests** · Unit tests cover ranges, unknown data and field isolation. The opt-in test `write_and_restore` changes and restores each control on a disposable GitHub Windows runner (Server 2025, build 26100). "Runner" in the last column means it passed there. "Hardware" means the runner has no such device and somebody must confirm it.

## Accessibility, windows, typing and pen

| Task | Control | Microsoft page | Notes | Checked |
|---|---|---|---|---|
| Stop or slow the blinking text cursor | `accessibility.caretBlink` | [SetCaretBlinkTime](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setcaretblinktime), [CursorBlinkRate](https://learn.microsoft.com/previous-versions/windows/it-pro/windows-server-2003/cc757455(v=ws.10)) | The function lasts until sign-out, so the documented value is stored too. Different values in both places are reported, not overwritten. | Runner |
| Ignore accidental key presses | `accessibility.slowKeysTime`, `.repeatKeysDelay`, `.repeatKeysRate`, `.bounceKeysTime` | [FILTERKEYS](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-filterkeys) | Windows rejects bounce time together with the other three. The ones not in use are unavailable. | Runner, bounce time by unit test |
| Switch key features off when the computer is idle | `accessibility.timeout`, `.timeoutMinutes`, `.timeoutSound` | [ACCESSTIMEOUT](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-accesstimeout) | Stored in milliseconds. A time that is no whole minute stays read-only. | Runner |
| See a flash instead of hearing a sound | `accessibility.visualAlert`, `.visualAlertStyle` | [SOUNDSENTRY](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-soundsentryw) | Two controls, so switching off keeps the chosen signal. | Runner |
| Use a contrast theme | `accessibility.contrast`, `.contrastShortcut`, `.contrastConfirm`, `.contrastSound` | [HIGHCONTRAST](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-highcontrastw) | The page asks callers to free the theme name. On build 26100 that corrupts the heap, so it is not freed. The theme changes in the background, so the write waits up to 8 seconds for it. | Runner, including an immediate undo |
| See touch and pen gestures | `accessibility.gestureFeedback`, `pen.visualEffects`, `pen.cursor` | [Gesture](https://learn.microsoft.com/windows/win32/winmsg/gesture-visualization), [Pen Visualization](https://msdn.microsoft.com/en-us/library/dn903653(v=vs.85)) | Bits of a shared value. A mixture is custom and stays read-only. | Runner stores it, effect needs hardware |
| Keep a language per app window, use the old language bar | `keyboard.perWindowInput`, `keyboard.languageBar` | [SPI_SETTHREADLOCALINPUTSETTINGS, SPI_SETSYSTEMLANGUAGEBAR](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | The language bar does not change the input switcher. | Runner |
| Stop apps from taking focus | `system.focusProtection` | [SPI_SETFOREGROUNDLOCKTIMEOUT](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | Windows refuses the change while another app is in front, for example from a script. | Runner |
| Grab window borders more easily | `system.borderWidth` | [SPI_SETBORDER](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | | Runner |
| Decide how long to wait for frozen apps | `system.hungAppTime`, `system.closeAppTime` | [SPI_SETHUNGAPPTIMEOUT, SPI_SETWAITTOKILLTIMEOUT](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | Unsaved work can be lost when the wait is short. | Runner |
| Use and lock the screen saver | `system.screenSaver`, `system.screenSaverLock`, `system.ignoreSimulatedInput` | [SPI_SETSCREENSAVEACTIVE and neighbours](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | Windows ignores the switch without a wait time, so it is unavailable then. Turning the lock off needs a separate confirmation. | Runner |
| Space desktop icons | `effects.iconSpacingX`, `effects.iconSpacingY` | [SPI_ICONHORIZONTALSPACING, SPI_ICONVERTICALSPACING](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | Changes the desktop at once. Smaller than an icon is refused. | Runner, desktop grid measured |
| Tune a precision touchpad | `touchpad.feedbackStrength`, `.clickForce`, `.zoneWidth`, `.zoneHeight` | [TOUCHPAD_PARAMETERS](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-touchpad_parameters_v1) | Zero keeps the size the manufacturer chose. | Unit tests, hardware |

### Left out after a test

| Candidate | Why |
|---|---|
| Snap distances (`SPI_SETMOUSEDRAGOUTTHRESHOLD`, `SPI_SETMOUSESIDEMOVETHRESHOLD`, all pen distances) | Windows accepts a new value and keeps the old one. Only the mouse docking distance changes, and Windows does not store it. |
| Master switch for effects (`SPI_SETUIEFFECTS`) | It changes what every other effect reports, so a profile with both could never be verified. |
| Confirmation and taskbar icon of Sticky, Filter, Toggle and Mouse keys | Microsoft describes these flags for Windows 95 to 2000 only. |
| Mouse keys boost with Ctrl (`iCtrlSpeed`) | Windows does not store it. |
| IME status window (`SPI_SETSHOWIMEUI`), ClearType switch (`SPI_SETCLEARTYPE`) | No visible effect with the Windows 11 IME, and the same result as the existing ClearType control. |

## Taskbar, Start, colors, desktop and File Explorer

Account values come from Microsoft's published settings reference for [Windows 10 and 11](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) and [Windows 11](https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11). They are editable only when Windows has stored them, which happens the first time somebody changes the option. RustDeck never creates a missing one. Explorer is told about a change and never restarted.

| Task | Control | Microsoft page | Notes | Checked |
|---|---|---|---|---|
| Combine taskbar buttons, on the main and other displays | `taskbar.combine`, `taskbar.combineOther` | [TaskbarGlomLevel](https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11), [MMTaskbarGlomLevel](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) | The taskbar regrouped at once. | Runner, taskbar measured |
| Hide the Task view button or the show desktop corner | `taskbar.taskView`, `taskbar.showDesktop` | [ShowTaskViewButton, TaskbarSd](https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11) | Both appeared and disappeared at once. | Runner, taskbar measured |
| Move the taskbar buttons to the left | `taskbar.alignment` | [TaskbarAl](https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11) | On the runner the buttons moved only after Explorer started again, so the title says a new sign-in may be needed. | Runner, taskbar measured |
| Calm the taskbar | `taskbar.badges`, `taskbar.flashing`, `taskbar.shareWindow`, `taskbar.searchHover` | [TaskbarBadges](https://learn.microsoft.com/windows/apps/develop/settings/settings-common), [TaskbarFlashing, TaskbarSn, OpenOnHover](https://learn.microsoft.com/windows/apps/develop/settings/settings-windows-11) | Effect not measured. | Runner stores it |
| Use the taskbar on several displays | `taskbar.allDisplays`, `taskbar.otherDisplays` | [MMTaskbarEnabled, MMTaskbarMode](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) | Needs more than one display. | Runner stores it, hardware |
| Keep Start and jump lists private | `start.recentApps`, `start.recentFiles` | [ShowRecentList, Start_TrackDocs](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) | | Runner stores it |
| Color Start and the taskbar | `theme.taskbarAccent`, `theme.autoAccent` | [ColorPrevalence, AutoColorization](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) | The first shows in the dark Windows mode only. The second picked a new accent color when the background changed next, not at once. | Runner, color measured |
| Fit the background picture | `desktop.wallpaperFit` | [IDesktopWallpaper](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper) | No file path is read. | Runner |
| Time and shuffle a slide show | `desktop.slideshowInterval`, `desktop.slideshowShuffle` | [SetSlideshowOptions](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-setslideshowoptions) | Only while a slide show is selected. Other intervals are custom and stay read-only. | Runner |
| Open with one click, see protected files | `explorer.singleClick`, `explorer.showProtected` | [SHELLSTATE](https://learn.microsoft.com/windows/win32/api/shlobj_core/ns-shlobj_core-shellstatew) | Showing protected files needs a separate confirmation. | Runner |
| USB messages | `devices.usbErrors`, `devices.weakCharger` | [NotifyOnUsbErrors, NotifyOnWeakCharger](https://learn.microsoft.com/windows/apps/develop/settings/settings-common) | Effect needs a faulty device or a weak charger. | Runner stores it, hardware |

Fifteen existing rows for colors, Start, typing and AutoPlay had raw registry names as search words. They now have the words people type, such as dark theme or auto correct, in both languages, and the coverage table names their condition.

### Left out after a test or by the rules

| Candidate | Why |
|---|---|
| Widgets button (`TaskbarDa`) | Windows 11 protects this value from other programs. |
| Text suggestions on the hardware keyboard (`EnableHwkbTextPrediction`), Game Bar shortcuts (`VKM…`) | The reference describes their data as key codes, which contradicts their names. |
| Default AutoPlay action for drives and memory cards | The descriptions of the two values contradict their lists of actions, and the runner has no removable drive to find out. |
| Open each folder in its own window, full path in the title (`WriteCabinetState`) | Microsoft may remove the function, and a missing export would stop the app from starting. |
| Touch keyboard size (`UserKeyboardScalingFactor`) | The reference gives a range from 1 to 1000 without a unit. |
