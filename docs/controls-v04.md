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

## Regional format

All values belong to the current user's regional format and to one locale: a draft for one format is refused after the person switches to another. They are read with [GetLocaleInfoEx](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-getlocaleinfoex) including the person's own changes and written with [SetLocaleInfoW](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-setlocaleinfow). Open apps are told about the change; some read it only when they start again. Anything that is not in the lists is a custom value: it is shown as such and never overwritten.

| Task | Control | Microsoft page | Notes | Checked |
|---|---|---|---|---|
| Use the Persian, Hijri or another calendar | `region.calendar` | [LOCALE_ICALENDARTYPE](https://learn.microsoft.com/windows/win32/intl/locale-icalendartype) | Only calendars that the current format offers, otherwise a clear refusal. | Runner, 8 formats |
| 12 or 24 hours | `region.clock24` | [LOCALE_STIMEFORMAT](https://learn.microsoft.com/windows/win32/intl/locale-stime-constants), [LOCALE_SSHORTTIME](https://learn.microsoft.com/windows/win32/intl/locale-sshorttime) | Changes the long and the short format together, only if the change can be undone exactly. A format without AM and PM names cannot use 12 hours. | Runner, 8 formats |
| Decimal and grouping symbols | `region.decimalSymbol`, `region.groupSymbol` | [LOCALE_SDECIMAL](https://learn.microsoft.com/windows/win32/intl/locale-sdecimal), [LOCALE_STHOUSAND](https://learn.microsoft.com/windows/win32/intl/locale-sthousand) | The two can never be equal, which would make numbers ambiguous. | Runner, 8 formats |
| The same for money | `region.currencyDecimalSymbol`, `region.currencyGroupSymbol` | [LOCALE_SMONDECIMALSEP, LOCALE_SMONTHOUSANDSEP](https://learn.microsoft.com/windows/win32/intl/locale-smon-constants) | Same rule. | Runner, 8 formats |
| Group digits, also as lakh and crore | `region.numberGrouping`, `region.currencyGrouping` | [LOCALE_SGROUPING](https://learn.microsoft.com/windows/win32/intl/locale-sgrouping), [LOCALE_SMONGROUPING](https://learn.microsoft.com/windows/win32/intl/locale-smon-constants) | | Runner, 8 formats |
| Where the currency symbol and the minus sign go | `region.currencyFormat`, `region.negativeCurrency`, `region.negativeSign` | [LOCALE_ICURRENCY](https://learn.microsoft.com/windows/win32/intl/locale-icurrency), [LOCALE_INEGCURR](https://learn.microsoft.com/windows/win32/intl/locale-ineg-constants), [LOCALE_SNEGATIVESIGN](https://learn.microsoft.com/windows/win32/intl/locale-snegativesign) | | Runner, 8 formats |
| Separator in CSV files and formulas | `region.listSeparator` | [LOCALE_SLIST](https://learn.microsoft.com/windows/win32/intl/locale-slist) | Four documented symbols. | Runner, 8 formats |

The runner was switched to eight formats: English (US and UK), German, French, Persian, Arabic, Korean and Hindi. For each one the person's regional settings were identical before and after. A program started after the change saw the new values.

Swapping both symbols of a pair takes three steps, because each single change would make them equal for a moment: move one to a space first. The order of day, month and year stays in Windows, because it cannot be put back exactly from the text of the pattern alone.

## Power mode, plan and battery protection

Plan values belong to the active power plan: a draft or an undo for one plan is refused while another plan is active. The mode and the choice of the plan itself have an owner of their own. Microsoft's pages explain what these settings do and the Windows SDK names them, but no page lists the numbers of the options. Those were read from Windows itself, which describes every option of a setting.

| Task | Control | Microsoft page | Notes | Checked |
|---|---|---|---|---|
| Choose speed or battery life | `power.modePlugged`, `power.modeBattery` | [PowerSetUserConfiguredACPowerMode](https://learn.microsoft.com/windows/win32/api/powrprof/nf-powrprof-powersetuserconfiguredacpowermode) and its DC twin | The slider of Windows Settings. Windows can override it for a while. Older Windows 11 builds lack the function and get a clear message. | Runner, read by a second program |
| Switch the power plan | `power.plan` | [PowerSetActiveScheme](https://learn.microsoft.com/windows/win32/api/powersetting/nf-powersetting-powersetactivescheme) | Only standard plans that are installed. A custom plan is shown as such and never replaced. | Runner, `powercfg` |
| Decide when the battery is low and what happens | `power.lowLevelBattery`, `power.lowActionBattery`, `power.lowNoticeBattery` | [discharge policies](https://learn.microsoft.com/windows/win32/power/discharge-policy-constants), [SYSTEM_POWER_LEVEL](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-system_power_level) | Never below the critical level. | Runner, `powercfg` |
| Save work before the battery is empty | `power.criticalLevelBattery`, `power.criticalActionBattery` | the same | Never above the low level. "Do nothing" is not offered, because the power would simply cut out. While running on battery, a level that would act at once is refused. | Runner, `powercfg` |
| Go back to sleep after an automatic wake | `power.unattendedSleepPlugged`, `…Battery` | [system wake-up events](https://learn.microsoft.com/windows/win32/power/system-wake-up-events) | In seconds, up to a day. | Runner, `powercfg` |
| Keep work through a power cut during sleep | `power.hybridSleepPlugged`, `…Battery` | [system power states](https://learn.microsoft.com/windows/win32/power/system-power-states) | Computers with traditional sleep only. | Runner, `powercfg` |
| Let recording apps run while the PC seems asleep | `power.awayModePlugged`, `…Battery` | [PowerSetRequest](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-powersetrequest) | Computers with traditional sleep only. | Runner, `powercfg` |
| Fan first or slower processor first | `power.coolingPlugged`, `…Battery` | [USER_POWER_POLICY](https://learn.microsoft.com/windows/win32/api/powrprof/ns-powrprof-user_power_policy) | Many laptops control their fan themselves. | Runner, `powercfg` |

In one draft the two battery levels move apart before they move closer, and a new plan comes last, after the changes reviewed for the present plan. Undoing such a mixed run takes two steps: first the plan, then the rest.

On the Windows Server runner every power change needs an administrator, also with Microsoft's own `powercfg`. Microsoft documents write access for signed-in users, and v0.3.0 was checked that way on Windows 11 Home. A person should confirm the new ones there once.

Left out: requiring a sign-in after sleep, which Windows reserves for administrators. Reserve battery level, USB selective suspend, wireless power saving, video playback, switchable graphics, the Energy Saver policy, the maximum processor frequency and core parking, because no Microsoft page explains their options.
