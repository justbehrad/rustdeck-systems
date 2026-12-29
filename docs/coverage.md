# Windows coverage

Reference system • Windows 11 Home x64, 10.0.26300.10251 • 2026-12-29

The matrix records the catalog test on this build. The search test checked English and Persian titles, identifier uniqueness, route resolution and allowlisted launch targets. Live read-only probes ran separately in the Windows adapter test suite. These probes made no changes. Opening each individual Windows page and visually verifying its destination remains untested.

| Measure | Result | Scope |
|---|---:|---|
| Required Windows URI suffixes indexed | 110/110 | Product specification §8 |
| Distinct documented URI suffixes indexed | 179/220 | Includes 69 additional conditional or less common Windows pages |
| Discoverable by title in both languages | 299/299 | Includes 19 navigation destinations |
| Direct controls | 90/280 | All entries except navigation |
| Read-only information | 7/7 | Seven information groups. Displays can include multiple monitors |
| Live reads of direct controls | 52/90 | Windows adapter tests, including Core Audio on two outputs. The 38 later additions need a run on Windows |
| Live rollback tests | 0/90 | Needs a separate authorized test account or VM. See QA for simulated changes |

## Direct controls

The Windows provider uses [SystemParametersInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow) for 84 current-user settings, the power plan functions for four timeouts and Core Audio for two settings per selected endpoint. Reads use [GetDoubleClickTime](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getdoubleclicktime) for the double-click interval and GetSystemMetricsForDpi for button swap and the double-click and drag distances. The adapter tests checked live reads of the first 52 controls and the scalar setter argument slots without issuing Windows writes. Window animation uses an `ANIMATIONINFO` structure. Reproduce the read-only pass on an interactive Windows desktop with `cargo test --locked -p deck-windows live_reads -- --ignored --nocapture`.

- UI effects, sound captions, keyboard preference and font smoothing affect compatible controls. Some apps implement their own appearance. Hover settings affect controls that honor the Windows defaults.
- Menu and tooltip fading depend on their corresponding animation switches. Window docking, restoring by dragging and vertical expansion require Snap windows.
- Pointer trail lengths of 0 and 1 both disable trails. RustDeck preserves the raw value. Hover activation delay and raising a window take effect when hover activation is enabled. Flash count applies to rejected foreground requests.
- Text contrast affects ClearType rendering. Changing contrast leaves the font smoothing mode untouched. Classic menu styles and gradient title bars depend on support from the application and theme.
- Sticky keys, Toggle keys, Filter keys and Mouse keys share one Windows structure per feature. RustDeck reads the whole structure immediately before writing and changes one switch, so timing, sounds and the other switch stay as they were. Momentary flags for latched modifiers and pressed buttons are never written back.
- Pointer precision is editable only in the two states the Windows mouse control panel writes. With custom acceleration thresholds or hybrid wheel routing, RustDeck shows an error instead of a value and offers no editor.
- Double-click and drag distances are read at 96 DPI because their setters take unscaled pixels. ClickLock hold time needs ClickLock. ClearType needs smooth font edges. Screen saver wait time has no visible effect without a selected screen saver and Windows can refuse the change while the session is locked.
- Screen and sleep timeouts belong to the active power plan. The plan is part of the recorded reading, so switching plans blocks an undo that would otherwise change a different plan. Firmware, organization policy and Modern Standby can override a timeout.
- Turning on Filter keys or swapping the mouse buttons needs the same separate confirmation as raising the volume. A profile skips settings this computer cannot read and lists the reason.
- Numeric controls use conservative editable intervals defined in `domain::numeric_bounds`. A preexisting custom value outside the interval prevents editing so RustDeck cannot overwrite a value it could not restore.

## Documentation comparison

The allowlist was compared with [Microsoft’s Settings URI reference](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings). Windows may hide a destination or redirect to a parent depending on the installed build, edition, policy or hardware. In particular, choose Advanced display under Display on Windows 11. The browser choice belongs to the user in [Windows Default apps](https://learn.microsoft.com/en-us/windows/apps/develop/windows-integration/default-apps-platform). An accepted launch request confirms only the handoff.

The minimum build appears where the URI reference identifies one for that behavior. A blank condition means the reference does not identify a special prerequisite for this use. The project baseline remains Windows 11 x64. No URL parameter is accepted. Additional candidates in the reference are excluded for these reasons.

* Removed, deprecated, or replaced by another page — `backup`, `defaultbrowsersettings`, `gaming-trueplay`, `personalization-glance`, `personalization-navbar`, `privacy-accessoryapps`, `privacy-advertisingid`, `privacy-backgroundapps`, `tabletmode`, `phone`.
* Operational, enrollment, or repair entry points — `workplace-repairtoken`, `signinoptions-launchfaceenrollment`, `signinoptions-launchfingerprintenrollment`, `signinoptions-launchpinenrollment`, `maps-downloadmaps`, `mobile-devices-addphone`, `mobile-devices-addphone-direct`, `signinoptions-launchsecuritykeyenrollment`, `windowsinsider-optin`, `windowsupdate-action`, `windowsupdate-restartoptions`, `windowsupdate-seekerondemand`.
* Aliases or deep links within a catalog page — `colors`, `privacy-general`, `keyboard`, `easeofaccess-colorfilter-adaptivecolorlink`, `easeofaccess-colorfilter-bluelightlink`, `easeofaccess-narrator-isautostartenabled`, `multitasking-sgupdate`.
* Needs a specific app or device argument — `appsfeatures-app`, `sound-properties`.
* Mobile, conditional, or specialized hardware outside the desktop test configuration — `provisioning`, `windowsanywhere`, `controlcenter`, `holographic-audio`, `privacy-holographic-environment`, `holographic-headset`, `holographic-management`, `holographic-startupandesktop`, `proximity`, `privacy-backgroundspatialperception`.

## Test matrix

The method and date apply to every row below. Run `cargo test --locked -p catalog` to repeat the offline lookup checks. Rows marked “Extra” are beyond the supplied minimum URI set. Refer to the per-language files under `assets/locales` for alternative names and manual fallback paths.

| Title | Route | ID | Method | Windows suffix | Condition | Result |
|---|---|---|---|---|---|---|
| Home | `home` | `home` | nav | — | — | Indexed |
| Profiles | `profiles` | `profiles` | nav | — | — | Indexed |
| History | `history` | `history` | nav | — | — | Indexed |
| Automations | `automations` | `automations` | nav | — | — | Indexed |
| System | `system` | `system` | nav | — | — | Indexed |
| Display | `display` | `display` | nav | — | — | Indexed |
| Audio | `audio` | `audio` | nav | — | — | Indexed |
| Devices | `devices` | `devices` | nav | — | — | Indexed |
| Network & internet | `network` | `network` | nav | — | — | Indexed |
| Personalization | `personalization` | `personalization` | nav | — | — | Indexed |
| Apps | `apps` | `apps` | nav | — | — | Indexed |
| Accounts | `accounts` | `accounts` | nav | — | — | Indexed |
| Time & language | `language` | `language` | nav | — | — | Indexed |
| Gaming | `gaming` | `gaming` | nav | — | — | Indexed |
| Accessibility | `accessibility` | `accessibility` | nav | — | — | Indexed |
| Privacy & security | `privacy` | `privacy` | nav | — | — | Indexed |
| Windows Update | `updates` | `updates` | nav | — | — | Indexed |
| Diagnostics | `diagnostics` | `diagnostics` | nav | — | — | Indexed |
| Preferences | `preferences` | `preferences` | nav | — | — | Indexed |
| Pointer speed | `devices/mouse` | `mouse.speed` | direct | — | — | Indexed |
| Locate pointer | `devices/mouse` | `mouse.locate` | direct | — | — | Indexed |
| Hide pointer while typing | `devices/mouse` | `mouse.hideTyping` | direct | — | — | Indexed |
| Vertical scrolling | `devices/mouse` | `mouse.lines` | direct | — | — | Indexed |
| Horizontal scrolling | `devices/mouse` | `mouse.chars` | direct | — | — | Indexed |
| Key repeat delay | `devices/keyboard` | `keyboard.delay` | direct | — | — | Indexed |
| Key repeat rate | `devices/keyboard` | `keyboard.rate` | direct | — | — | Indexed |
| Underline access keys | `devices/keyboard` | `keyboard.cues` | direct | — | — | Indexed |
| Output volume | `audio/output` | `audio.volume` | direct | — | Requires a connected audio output | Indexed |
| Mute output | `audio/output` | `audio.mute` | direct | — | Requires a connected audio output | Indexed |
| Move pointer to default dialog button | `devices/mouse` | `mouse.snap` | direct | — | — | Indexed |
| ClickLock for dragging | `devices/mouse` | `mouse.clickLock` | direct | — | — | Indexed |
| Pointer shadow | `devices/mouse` | `mouse.shadow` | direct | — | — | Indexed |
| Hover delay (ms) | `devices/mouse` | `mouse.hoverTime` | direct | — | — | Indexed |
| Hover area width (px) | `devices/mouse` | `mouse.hoverWidth` | direct | — | — | Indexed |
| Hover area height (px) | `devices/mouse` | `mouse.hoverHeight` | direct | — | — | Indexed |
| Prefer keyboard navigation in supported apps | `devices/keyboard` | `keyboard.preference` | direct | — | — | Indexed |
| Animation effects in apps | `accessibility/visual` | `accessibility.animations` | direct | — | — | Indexed |
| Ask apps to caption sounds | `accessibility/visual` | `accessibility.showSounds` | direct | — | — | Indexed |
| Focus border width (px) | `accessibility/visual` | `accessibility.focusWidth` | direct | — | — | Indexed |
| Focus border height (px) | `accessibility/visual` | `accessibility.focusHeight` | direct | — | — | Indexed |
| Notification duration (seconds) | `accessibility/visual` | `accessibility.messageDuration` | direct | — | — | Indexed |
| Animate drop-down lists | `personalization/effects` | `effects.comboAnimation` | direct | — | — | Indexed |
| Smooth scrolling in list boxes | `personalization/effects` | `effects.smoothLists` | direct | — | — | Indexed |
| Animate menus | `personalization/effects` | `effects.menuAnimation` | direct | — | — | Indexed |
| Fade animated menus instead of sliding | `personalization/effects` | `effects.menuFade` | direct | — | — | Indexed |
| Fade selected menu items | `personalization/effects` | `effects.selectionFade` | direct | — | — | Indexed |
| Animate tooltips | `personalization/effects` | `effects.tooltipAnimation` | direct | — | — | Indexed |
| Fade animated tooltips instead of sliding | `personalization/effects` | `effects.tooltipFade` | direct | — | — | Indexed |
| Submenu delay (ms) | `personalization/effects` | `effects.menuDelay` | direct | — | — | Indexed |
| Shadows on supported windows | `personalization/effects` | `effects.dropShadow` | direct | — | — | Indexed |
| System warning beep | `system/sounds` | `system.beep` | direct | — | — | Indexed |
| Smooth font edges | `display/text` | `display.smoothing` | direct | — | — | Indexed |
| Text cursor thickness (px) | `accessibility/visual` | `accessibility.caretWidth` | direct | — | — | Indexed |
| Snap windows | `system/multitasking` | `system.arrange` | direct | — | — | Indexed |
| Snap by dragging to a screen edge | `system/multitasking` | `system.dock` | direct | — | — | Indexed |
| Restore maximized windows by dragging the title bar | `system/multitasking` | `system.dragRestore` | direct | — | — | Indexed |
| Expand vertically when resizing to a screen edge | `system/multitasking` | `system.snapSize` | direct | — | — | Indexed |
| Show window contents while dragging | `system/multitasking` | `system.dragContent` | direct | — | — | Indexed |
| Double-click interval (ms) | `devices/mouse` | `mouse.doubleClickTime` | direct | — | — | Indexed |
| Pointer trail length (0 or 1 off) | `devices/mouse` | `mouse.trails` | direct | — | — | Indexed |
| ClearType text contrast | `display/text` | `display.clearTypeContrast` | direct | — | ClearType rendering | Indexed |
| Activate windows on hover | `system/multitasking` | `system.hoverActivate` | direct | — | — | Indexed |
| Bring hover-activated windows to front | `system/multitasking` | `system.hoverRaise` | direct | — | Hover activation | Indexed |
| Window activation delay on hover (ms) | `system/multitasking` | `system.hoverDelay` | direct | — | Hover activation | Indexed |
| Taskbar button flash count | `system/multitasking` | `system.flashCount` | direct | — | — | Indexed |
| Animate minimizing and restoring windows | `personalization/effects` | `effects.windowAnimation` | direct | — | — | Indexed |
| Wrap long icon labels | `personalization/effects` | `effects.iconWrap` | direct | — | — | Indexed |
| Flat menus in classic apps | `personalization/effects` | `effects.flatMenus` | direct | — | Compatible menus | Indexed |
| Right-align pop-up menus | `personalization/effects` | `effects.rightMenus` | direct | — | — | Indexed |
| Highlight items on hover | `personalization/effects` | `effects.hotTracking` | direct | — | — | Indexed |
| Gradient title bars in classic apps | `personalization/effects` | `effects.gradientTitles` | direct | — | Compatible title bars | Indexed |
| Enhance pointer precision | `devices/mouse` | `mouse.precision` | direct | — | — | Indexed |
| Swap left and right mouse buttons | `devices/mouse` | `mouse.swapButtons` | direct | — | — | Indexed |
| Scroll inactive windows on hover | `devices/mouse` | `mouse.hoverScroll` | direct | — | — | Indexed |
| ClickLock hold time (ms) | `devices/mouse` | `mouse.clickLockTime` | direct | — | ClickLock | Indexed |
| Double-click area width (px) | `devices/mouse` | `mouse.doubleClickWidth` | direct | — | — | Indexed |
| Double-click area height (px) | `devices/mouse` | `mouse.doubleClickHeight` | direct | — | — | Indexed |
| Horizontal distance before dragging starts (px) | `devices/mouse` | `mouse.dragWidth` | direct | — | — | Indexed |
| Vertical distance before dragging starts (px) | `devices/mouse` | `mouse.dragHeight` | direct | — | — | Indexed |
| Sticky keys | `accessibility/keys` | `accessibility.stickyKeys` | direct | — | — | Indexed |
| Sticky keys shortcut (Shift five times) | `accessibility/keys` | `accessibility.stickyShortcut` | direct | — | — | Indexed |
| Toggle keys sounds | `accessibility/keys` | `accessibility.toggleKeys` | direct | — | — | Indexed |
| Toggle keys shortcut (hold Num Lock) | `accessibility/keys` | `accessibility.toggleShortcut` | direct | — | — | Indexed |
| Filter keys | `accessibility/keys` | `accessibility.filterKeys` | direct | — | — | Indexed |
| Filter keys shortcut (hold right Shift) | `accessibility/keys` | `accessibility.filterShortcut` | direct | — | — | Indexed |
| Mouse keys | `accessibility/keys` | `accessibility.mouseKeys` | direct | — | — | Indexed |
| Mouse keys shortcut (left Alt + left Shift + Num Lock) | `accessibility/keys` | `accessibility.mouseKeysShortcut` | direct | — | — | Indexed |
| Hide background images where possible | `accessibility/visual` | `accessibility.hideBackgrounds` | direct | — | Compatible apps | Indexed |
| Prefer audio descriptions in videos | `accessibility/visual` | `accessibility.audioDescription` | direct | — | Compatible video apps | Indexed |
| Use ClearType when smoothing fonts | `display/text` | `display.clearType` | direct | — | Smooth font edges | Indexed |
| RGB subpixel order for ClearType (off for BGR) | `display/text` | `display.subpixelRgb` | direct | — | ClearType rendering | Indexed |
| Screen saver wait time (seconds, 0 not set) | `system/screensaver` | `system.screenSaverDelay` | direct | — | A selected screen saver | Indexed |
| Sticky keys sound for modifier keys | `accessibility/keys` | `accessibility.stickySound` | direct | — | Sticky keys | Indexed |
| Lock modifier key when pressed twice | `accessibility/keys` | `accessibility.stickyLock` | direct | — | Sticky keys | Indexed |
| Turn off Sticky keys when two keys are pressed together | `accessibility/keys` | `accessibility.stickyTwoKeysOff` | direct | — | Sticky keys | Indexed |
| Sound when the Sticky keys shortcut is used | `accessibility/keys` | `accessibility.stickyShortcutSound` | direct | — | Sticky keys shortcut | Indexed |
| Sound when the Toggle keys shortcut is used | `accessibility/keys` | `accessibility.toggleShortcutSound` | direct | — | Toggle keys shortcut | Indexed |
| Filter keys click sound | `accessibility/keys` | `accessibility.filterClick` | direct | — | Filter keys | Indexed |
| Sound when the Filter keys shortcut is used | `accessibility/keys` | `accessibility.filterShortcutSound` | direct | — | Filter keys shortcut | Indexed |
| Sound when the Mouse keys shortcut is used | `accessibility/keys` | `accessibility.mouseKeysShortcutSound` | direct | — | Mouse keys shortcut | Indexed |
| Hold Ctrl to speed up and Shift to slow down Mouse keys | `accessibility/keys` | `accessibility.mouseKeysModifiers` | direct | — | Mouse keys | Indexed |
| Use Mouse keys when Num Lock is on | `accessibility/keys` | `accessibility.mouseKeysNumLock` | direct | — | Mouse keys | Indexed |
| Mouse keys top speed | `accessibility/keys` | `accessibility.mouseKeysSpeed` | direct | — | Mouse keys | Indexed |
| Mouse keys time to top speed (ms) | `accessibility/keys` | `accessibility.mouseKeysRamp` | direct | — | Mouse keys | Indexed |
| Touch feedback (0 off, 1 on, 2 larger) | `accessibility/touch` | `accessibility.touchFeedback` | direct | — | Requires a touchscreen | Indexed |
| Turn off screen when plugged in (seconds, 0 never) | `system/power` | `power.screenOffPlugged` | direct | — | — | Indexed |
| Turn off screen on battery (seconds, 0 never) | `system/power` | `power.screenOffBattery` | direct | — | Requires a battery | Indexed |
| Sleep when plugged in (seconds, 0 never) | `system/power` | `power.sleepPlugged` | direct | — | — | Indexed |
| Sleep on battery (seconds, 0 never) | `system/power` | `power.sleepBattery` | direct | — | Requires a battery | Indexed |
| Windows build | `system` | `info.build` | info | — | — | Indexed |
| Physical memory | `system` | `info.memory` | info | — | — | Indexed |
| Free space on system drive | `system` | `info.storage` | info | — | — | Indexed |
| Power source | `system` | `info.power` | info | — | — | Indexed |
| Battery level | `system` | `info.battery` | info | — | Requires a battery | Indexed |
| Connection type | `network` | `info.network` | info | — | — | Indexed |
| Active displays | `display` | `info.display` | info | — | — | Indexed |
| Advanced mouse settings | `devices/mouse` | `manual.mouse` | manual | — | — | Indexed |
| Keyboard repeat settings | `devices/keyboard` | `manual.keyboard` | manual | — | — | Indexed |
| Classic sound panel | `audio/output` | `manual.audio` | manual | — | — | Indexed |
| Power plans | `system` | `manual.power` | manual | — | — | Indexed |
| About this PC | `system/about` | `about` | link | `about` | — | Indexed |
| Power & battery | `system/powersleep` | `powersleep` | link | `powersleep` | — | Indexed |
| Energy recommendations | `system/energyrecommendations` | `energyrecommendations` | link | `energyrecommendations` | Build 22624+ | Indexed |
| Energy saver | `system/batterysaver` | `batterysaver` | link | `batterysaver` | Requires a battery | Indexed |
| Battery usage | `system/batterysaver-usagedetails` | `batterysaver-usagedetails` | link | `batterysaver-usagedetails` | Requires a battery | Indexed |
| Storage | `system/storagesense` | `storagesense` | link | `storagesense` | — | Indexed |
| Storage Sense | `system/storagepolicies` | `storagepolicies` | link | `storagepolicies` | — | Indexed |
| Cleanup recommendations | `system/storagerecommendations` | `storagerecommendations` | link | `storagerecommendations` | — | Indexed |
| Disks & volumes | `system/disksandvolumes` | `disksandvolumes` | link | `disksandvolumes` | — | Indexed |
| Where new content is saved | `system/savelocations` | `savelocations` | link | `savelocations` | — | Indexed |
| Notifications | `system/notifications` | `notifications` | link | `notifications` | — | Indexed |
| Multitasking | `system/multitasking` | `multitasking` | link | `multitasking` | — | Indexed |
| Clipboard | `system/clipboard` | `clipboard` | link | `clipboard` | — | Indexed |
| Projecting to this PC | `system/project` | `project` | link | `project` | Requires wireless display support | Indexed |
| Remote Desktop | `system/remotedesktop` | `remotedesktop` | link | `remotedesktop` | Hosting needs a supported Windows edition | Indexed |
| Windows activation | `system/activation` | `activation` | link | `activation` | — | Indexed |
| Troubleshooting | `system/troubleshoot` | `troubleshoot` | link | `troubleshoot` | — | Indexed |
| Recovery options | `system/recovery` | `recovery` | link | `recovery` | — | Indexed |
| Display settings | `display/display` | `win.display` | link | `display` | — | Indexed |
| Advanced display | `display/display-advanced` | `display-advanced` | link | `display-advanced` | — | Indexed |
| Graphics preferences | `display/display-advancedgraphics` | `display-advancedgraphics` | link | `display-advancedgraphics` | Requires advanced graphics support | Indexed |
| Night light | `display/nightlight` | `nightlight` | link | `nightlight` | — | Indexed |
| Sound settings | `audio/sound` | `sound` | link | `sound` | — | Indexed |
| All sound devices | `audio/sound-devices` | `sound-devices` | link | `sound-devices` | — | Indexed |
| Volume mixer | `audio/apps-volume` | `apps-volume` | link | `apps-volume` | — | Indexed |
| Microphone input | `audio/input` | `sound-defaultinputproperties` | link | `sound-defaultinputproperties` | Requires a connected audio input | Indexed |
| Default audio output | `audio/output` | `sound-defaultoutputproperties` | link | `sound-defaultoutputproperties` | Requires a connected audio output | Indexed |
| More mouse settings | `devices/mouse` | `mousetouchpad` | link | `mousetouchpad` | — | Indexed |
| Touchpad | `devices/devices-touchpad` | `devices-touchpad` | link | `devices-touchpad` | Requires a touchpad | Indexed |
| Bluetooth | `devices/bluetooth` | `bluetooth` | link | `bluetooth` | Requires a Bluetooth adapter | Indexed |
| Connected devices | `devices/connecteddevices` | `connecteddevices` | link | `connecteddevices` | — | Indexed |
| Printers & scanners | `devices/printers` | `printers` | link | `printers` | — | Indexed |
| Cameras | `devices/camera` | `camera` | link | `camera` | Requires a camera · Build 22000+ | Indexed |
| Pen & Windows Ink | `devices/pen` | `pen` | link | `pen` | Requires a compatible pen | Indexed |
| USB devices | `devices/usb` | `usb` | link | `usb` | — | Indexed |
| AutoPlay | `devices/autoplay` | `autoplay` | link | `autoplay` | — | Indexed |
| Touch | `devices/devices-touch` | `devices-touch` | link | `devices-touch` | Requires a touchscreen | Indexed |
| Network status | `network/network-status` | `network-status` | link | `network-status` | — | Indexed |
| Wi-Fi | `network/network-wifi` | `network-wifi` | link | `network-wifi` | Requires a Wi-Fi adapter | Indexed |
| Known networks | `network/network-wifisettings` | `network-wifisettings` | link | `network-wifisettings` | Requires a Wi-Fi adapter | Indexed |
| Ethernet | `network/network-ethernet` | `network-ethernet` | link | `network-ethernet` | Requires an Ethernet adapter | Indexed |
| VPN | `network/network-vpn` | `network-vpn` | link | `network-vpn` | — | Indexed |
| Proxy | `network/network-proxy` | `network-proxy` | link | `network-proxy` | — | Indexed |
| Airplane mode | `network/network-airplanemode` | `network-airplanemode` | link | `network-airplanemode` | — | Indexed |
| Mobile hotspot | `network/network-mobilehotspot` | `network-mobilehotspot` | link | `network-mobilehotspot` | Requires a Wi-Fi adapter | Indexed |
| Advanced network settings | `network/network-advancedsettings` | `network-advancedsettings` | link | `network-advancedsettings` | — | Indexed |
| Cellular & SIM | `network/network-cellular` | `network-cellular` | link | `network-cellular` | Requires a cellular modem | Indexed |
| Personalization settings | `personalization/personalization` | `win.personalization` | link | `personalization` | — | Indexed |
| Desktop background | `personalization/personalization-background` | `personalization-background` | link | `personalization-background` | — | Indexed |
| Colors | `personalization/personalization-colors` | `personalization-colors` | link | `personalization-colors` | — | Indexed |
| Lock screen | `personalization/lockscreen` | `lockscreen` | link | `lockscreen` | — | Indexed |
| Start menu | `personalization/personalization-start` | `personalization-start` | link | `personalization-start` | — | Indexed |
| Taskbar | `personalization/taskbar` | `taskbar` | link | `taskbar` | — | Indexed |
| Themes | `personalization/themes` | `themes` | link | `themes` | — | Indexed |
| Fonts | `personalization/fonts` | `fonts` | link | `fonts` | — | Indexed |
| Installed apps | `apps/appsfeatures` | `appsfeatures` | link | `appsfeatures` | — | Indexed |
| Default apps | `apps/defaultapps` | `defaultapps` | link | `defaultapps` | — | Indexed |
| Startup apps | `apps/startupapps` | `startupapps` | link | `startupapps` | — | Indexed |
| Optional features | `apps/optionalfeatures` | `optionalfeatures` | link | `optionalfeatures` | — | Indexed |
| Apps for websites | `apps/appsforwebsites` | `appsforwebsites` | link | `appsforwebsites` | — | Indexed |
| Video playback | `apps/videoplayback` | `videoplayback` | link | `videoplayback` | — | Indexed |
| Your info | `accounts/yourinfo` | `yourinfo` | link | `yourinfo` | — | Indexed |
| Sign-in options | `accounts/signinoptions` | `signinoptions` | link | `signinoptions` | — | Indexed |
| Email & accounts | `accounts/emailandaccounts` | `emailandaccounts` | link | `emailandaccounts` | — | Indexed |
| Other users | `accounts/otherusers` | `otherusers` | link | `otherusers` | — | Indexed |
| Access work or school | `accounts/workplace` | `workplace` | link | `workplace` | — | Indexed |
| Windows backup | `accounts/sync` | `sync` | link | `sync` | — | Indexed |
| Date & time | `language/dateandtime` | `dateandtime` | link | `dateandtime` | — | Indexed |
| Language & region | `language/regionlanguage` | `regionlanguage` | link | `regionlanguage` | — | Indexed |
| Regional format | `language/regionformatting` | `regionformatting` | link | `regionformatting` | — | Indexed |
| Typing | `language/typing` | `typing` | link | `typing` | — | Indexed |
| Advanced keyboard settings | `devices/keyboard` | `keyboard-advanced` | link | `keyboard-advanced` | — | Indexed |
| Speech settings | `language/speech` | `speech` | link | `speech` | — | Indexed |
| Game Bar | `gaming/gaming-gamebar` | `gaming-gamebar` | link | `gaming-gamebar` | — | Indexed |
| Captures | `gaming/gaming-gamedvr` | `gaming-gamedvr` | link | `gaming-gamedvr` | — | Indexed |
| Game Mode | `gaming/gaming-gamemode` | `gaming-gamemode` | link | `gaming-gamemode` | — | Indexed |
| Text size | `accessibility/easeofaccess-display` | `easeofaccess-display` | link | `easeofaccess-display` | — | Indexed |
| Visual effects | `accessibility/easeofaccess-visualeffects` | `easeofaccess-visualeffects` | link | `easeofaccess-visualeffects` | — | Indexed |
| Mouse pointer & touch | `accessibility/easeofaccess-mousepointer` | `easeofaccess-mousepointer` | link | `easeofaccess-mousepointer` | — | Indexed |
| Magnifier | `accessibility/easeofaccess-magnifier` | `easeofaccess-magnifier` | link | `easeofaccess-magnifier` | — | Indexed |
| Color filters | `accessibility/easeofaccess-colorfilter` | `easeofaccess-colorfilter` | link | `easeofaccess-colorfilter` | — | Indexed |
| Contrast themes | `accessibility/easeofaccess-highcontrast` | `easeofaccess-highcontrast` | link | `easeofaccess-highcontrast` | — | Indexed |
| Narrator | `accessibility/easeofaccess-narrator` | `easeofaccess-narrator` | link | `easeofaccess-narrator` | — | Indexed |
| Audio accessibility | `accessibility/easeofaccess-audio` | `easeofaccess-audio` | link | `easeofaccess-audio` | — | Indexed |
| Captions | `accessibility/easeofaccess-closedcaptioning` | `easeofaccess-closedcaptioning` | link | `easeofaccess-closedcaptioning` | — | Indexed |
| Keyboard accessibility | `accessibility/easeofaccess-keyboard` | `easeofaccess-keyboard` | link | `easeofaccess-keyboard` | — | Indexed |
| Mouse keys | `accessibility/easeofaccess-mouse` | `easeofaccess-mouse` | link | `easeofaccess-mouse` | — | Indexed |
| General privacy | `privacy/privacy` | `win.privacy` | link | `privacy` | — | Indexed |
| Windows Security | `privacy/windowsdefender` | `windowsdefender` | link | `windowsdefender` | — | Indexed |
| Device encryption | `privacy/deviceencryption` | `deviceencryption` | link | `deviceencryption` | Requires device encryption support | Indexed |
| Find my device | `privacy/findmydevice` | `findmydevice` | link | `findmydevice` | — | Indexed |
| Location access | `privacy/privacy-location` | `privacy-location` | link | `privacy-location` | — | Indexed |
| Camera access | `privacy/privacy-webcam` | `privacy-webcam` | link | `privacy-webcam` | — | Indexed |
| Microphone access | `privacy/privacy-microphone` | `privacy-microphone` | link | `privacy-microphone` | — | Indexed |
| Notification access | `privacy/privacy-notifications` | `privacy-notifications` | link | `privacy-notifications` | — | Indexed |
| Account info access | `privacy/privacy-accountinfo` | `privacy-accountinfo` | link | `privacy-accountinfo` | — | Indexed |
| Contacts access | `privacy/privacy-contacts` | `privacy-contacts` | link | `privacy-contacts` | — | Indexed |
| Calendar access | `privacy/privacy-calendar` | `privacy-calendar` | link | `privacy-calendar` | — | Indexed |
| Documents access | `privacy/privacy-documents` | `privacy-documents` | link | `privacy-documents` | — | Indexed |
| Downloads access | `privacy/privacy-downloadsfolder` | `privacy-downloadsfolder` | link | `privacy-downloadsfolder` | — | Indexed |
| Pictures access | `privacy/privacy-pictures` | `privacy-pictures` | link | `privacy-pictures` | — | Indexed |
| Videos access | `privacy/privacy-videos` | `privacy-videos` | link | `privacy-videos` | — | Indexed |
| Diagnostics & feedback | `privacy/privacy-feedback` | `privacy-feedback` | link | `privacy-feedback` | — | Indexed |
| Search permissions | `privacy/search-permissions` | `search-permissions` | link | `search-permissions` | — | Indexed |
| Check Windows Update settings | `updates/windowsupdate` | `windowsupdate` | link | `windowsupdate` | — | Indexed |
| Update history | `updates/windowsupdate-history` | `windowsupdate-history` | link | `windowsupdate-history` | — | Indexed |
| Active hours | `updates/windowsupdate-activehours` | `windowsupdate-activehours` | link | `windowsupdate-activehours` | — | Indexed |
| Advanced update options | `updates/windowsupdate-options` | `windowsupdate-options` | link | `windowsupdate-options` | — | Indexed |
| Optional updates | `updates/windowsupdate-optionalupdates` | `windowsupdate-optionalupdates` | link | `windowsupdate-optionalupdates` | — | Indexed |
| Delivery Optimization | `updates/delivery-optimization` | `delivery-optimization` | link | `delivery-optimization` | — | Indexed |
| Organization provisioning packages | `accounts/workplace-provisioning` | `workplace-provisioning` | link | `workplace-provisioning` · Extra | Requires organizational configuration | Indexed |
| Kiosk settings | `accounts/assignedaccess` | `assignedaccess` | link | `assignedaccess` · Extra | Requires a compatible Windows edition | Indexed |
| Dynamic lock | `accounts/signinoptions-dynamiclock` | `signinoptions-dynamiclock` | link | `signinoptions-dynamiclock` · Extra | Requires a Bluetooth adapter | Indexed |
| Family group | `accounts/family-group` | `family-group` | link | `family-group` · Extra | — | Indexed |
| Offline maps | `apps/maps` | `maps` | link | `maps` · Extra | May be unavailable on newer builds | Indexed |
| Pen shortcut button | `devices/pen-button` | `pen-button` | link | `pen-button` · Extra | Requires a compatible pen | Indexed |
| Hardware keyboard suggestions | `language/devicestyping-hwkbtextsuggestions` | `devicestyping-hwkbtextsuggestions` | link | `devicestyping-hwkbtextsuggestions` · Extra | — | Indexed |
| Surface Dial | `devices/wheel` | `wheel` | link | `wheel` · Extra | Requires a paired Surface Dial | Indexed |
| Mobile devices | `devices/mobile-devices` | `mobile-devices` | link | `mobile-devices` · Extra | — | Indexed |
| Eye control | `accessibility/easeofaccess-eyecontrol` | `easeofaccess-eyecontrol` | link | `easeofaccess-eyecontrol` · Extra | Requires an eye tracker | Indexed |
| Hearing devices | `accessibility/easeofaccess-hearingaids` | `easeofaccess-hearingaids` | link | `easeofaccess-hearingaids` · Extra | Requires compatible hearing devices · Build 26100+ | Indexed |
| Voice access | `accessibility/easeofaccess-speechrecognition` | `easeofaccess-speechrecognition` | link | `easeofaccess-speechrecognition` · Extra | — | Indexed |
| Text cursor | `accessibility/easeofaccess-cursor` | `easeofaccess-cursor` | link | `easeofaccess-cursor` · Extra | — | Indexed |
| App extensions | `apps/extras` | `extras` | link | `extras` · Extra | Requires a compatible app | Indexed |
| Xbox mode | `gaming/gaming-fullscreen` | `gaming-fullscreen` | link | `gaming-fullscreen` · Extra | Requires a compatible app | Indexed |
| Silence notifications during games | `gaming/quietmomentsgame` | `quietmomentsgame` | link | `quietmomentsgame` · Extra | — | Indexed |
| Dial-up connections | `network/network-dialup` | `network-dialup` | link | `network-dialup` · Extra | — | Indexed |
| DirectAccess | `network/network-directaccess` | `network-directaccess` | link | `network-directaccess` · Extra | Requires organizational configuration | Indexed |
| Wi-Fi provisioning | `network/wifi-provisioning` | `wifi-provisioning` | link | `wifi-provisioning` · Extra | Requires organizational configuration | Indexed |
| Start menu folders | `personalization/personalization-start-places` | `personalization-start-places` | link | `personalization-start-places` · Extra | — | Indexed |
| Copilot key preferences | `personalization/personalization-textinput-copilot-hardwarekey` | `personalization-textinput-copilot-hardwarekey` | link | `personalization-textinput-copilot-hardwarekey` · Extra | Requires a compatible keyboard | Indexed |
| Dynamic lighting | `personalization/personalization-lighting` | `personalization-lighting` | link | `personalization-lighting` · Extra | Requires compatible lighting equipment | Indexed |
| Text input themes | `personalization/personalization-textinput` | `personalization-textinput` | link | `personalization-textinput` · Extra | — | Indexed |
| Touch keyboard | `personalization/personalization-touchkeyboard` | `personalization-touchkeyboard` | link | `personalization-touchkeyboard` · Extra | Requires a touchscreen | Indexed |
| Device usage | `personalization/deviceusage` | `deviceusage` | link | `deviceusage` · Extra | — | Indexed |
| Activity history | `privacy/privacy-activityhistory` | `privacy-activityhistory` | link | `privacy-activityhistory` · Extra | — | Indexed |
| App diagnostics access | `privacy/privacy-appdiagnostics` | `privacy-appdiagnostics` | link | `privacy-appdiagnostics` · Extra | — | Indexed |
| Automatic file downloads | `privacy/privacy-automaticfiledownloads` | `privacy-automaticfiledownloads` | link | `privacy-automaticfiledownloads` · Extra | — | Indexed |
| Call history access | `privacy/privacy-callhistory` | `privacy-callhistory` | link | `privacy-callhistory` · Extra | — | Indexed |
| Email access | `privacy/privacy-email` | `privacy-email` | link | `privacy-email` · Extra | — | Indexed |
| Eye tracker access | `privacy/privacy-eyetracker` | `privacy-eyetracker` | link | `privacy-eyetracker` · Extra | Requires an eye tracker | Indexed |
| File system access | `privacy/privacy-broadfilesystemaccess` | `privacy-broadfilesystemaccess` | link | `privacy-broadfilesystemaccess` · Extra | — | Indexed |
| Screen capture access | `privacy/privacy-graphicscaptureprogrammatic` | `privacy-graphicscaptureprogrammatic` | link | `privacy-graphicscaptureprogrammatic` · Extra | — | Indexed |
| Screenshot borders | `privacy/privacy-graphicscapturewithoutborder` | `privacy-graphicscapturewithoutborder` | link | `privacy-graphicscapturewithoutborder` · Extra | — | Indexed |
| Inking and typing privacy | `privacy/privacy-speechtyping` | `privacy-speechtyping` | link | `privacy-speechtyping` · Extra | — | Indexed |
| Messaging access | `privacy/privacy-messaging` | `privacy-messaging` | link | `privacy-messaging` · Extra | — | Indexed |
| Motion sensor access | `privacy/privacy-motion` | `privacy-motion` | link | `privacy-motion` · Extra | Requires a motion sensor | Indexed |
| Music library access | `privacy/privacy-musiclibrary` | `privacy-musiclibrary` | link | `privacy-musiclibrary` · Extra | — | Indexed |
| Other device access | `privacy/privacy-customdevices` | `privacy-customdevices` | link | `privacy-customdevices` · Extra | — | Indexed |
| Phone call access | `privacy/privacy-phonecalls` | `privacy-phonecalls` | link | `privacy-phonecalls` · Extra | — | Indexed |
| Wireless radio access | `privacy/privacy-radios` | `privacy-radios` | link | `privacy-radios` · Extra | — | Indexed |
| Online speech recognition | `privacy/privacy-speech` | `privacy-speech` | link | `privacy-speech` · Extra | — | Indexed |
| Task access | `privacy/privacy-tasks` | `privacy-tasks` | link | `privacy-tasks` · Extra | — | Indexed |
| Voice activation | `privacy/privacy-voiceactivation` | `privacy-voiceactivation` | link | `privacy-voiceactivation` · Extra | — | Indexed |
| Windows Search | `privacy/search` | `search` | link | `search` · Extra | — | Indexed |
| Search details | `privacy/search-moredetails` | `search-moredetails` | link | `search-moredetails` · Extra | — | Indexed |
| Battery saver preferences | `system/batterysaver-settings` | `batterysaver-settings` | link | `batterysaver-settings` · Extra | Requires a battery | Indexed |
| Screen rotation | `display/screenrotation` | `screenrotation` | link | `screenrotation` · Extra | Requires a motion sensor | Indexed |
| Silence notifications during projection | `system/quietmomentspresentation` | `quietmomentspresentation` | link | `quietmomentspresentation` · Extra | — | Indexed |
| Schedule quiet hours | `system/quietmomentsscheduled` | `quietmomentsscheduled` | link | `quietmomentsscheduled` · Extra | — | Indexed |
| Do not disturb rules | `system/quiethours` | `quiethours` | link | `quiethours` · Extra | — | Indexed |
| Default graphics settings | `display/display-advancedgraphics-default` | `display-advancedgraphics-default` | link | `display-advancedgraphics-default` · Extra | Requires advanced graphics support | Indexed |
| Share across devices | `apps/crossdevice` | `crossdevice` | link | `crossdevice` · Extra | — | Indexed |
| Presence sensing | `privacy/presence` | `presence` | link | `presence` · Extra | Requires a presence sensor · Build 22624+ | Indexed |
| Delivery activity monitor | `updates/delivery-optimization-activity` | `delivery-optimization-activity` | link | `delivery-optimization-activity` · Extra | — | Indexed |
| Advanced delivery options | `updates/delivery-optimization-advanced` | `delivery-optimization-advanced` | link | `delivery-optimization-advanced` · Extra | — | Indexed |
| Developer settings | `system/developers` | `developers` | link | `developers` · Extra | — | Indexed |
| Windows Insider Program | `updates/windowsinsider` | `windowsinsider` | link | `windowsinsider` · Extra | Requires Windows Insider enrollment | Indexed |
| Japanese IME | `language/regionlanguage-jpnime` | `regionlanguage-jpnime` | link | `regionlanguage-jpnime` · Extra | Requires the corresponding input method | Indexed |
| Bopomofo IME | `language/regionlanguage-bpmfime` | `regionlanguage-bpmfime` | link | `regionlanguage-bpmfime` · Extra | Requires the corresponding input method | Indexed |
| Cangjie IME | `language/regionlanguage-cangjieime` | `regionlanguage-cangjieime` | link | `regionlanguage-cangjieime` · Extra | Requires the corresponding input method | Indexed |
| Wubi user phrases IME | `language/regionlanguage-chsime-wubi-udp` | `regionlanguage-chsime-wubi-udp` | link | `regionlanguage-chsime-wubi-udp` · Extra | Requires the corresponding input method | Indexed |
| Quick IME | `language/regionlanguage-quickime` | `regionlanguage-quickime` | link | `regionlanguage-quickime` · Extra | Requires the corresponding input method | Indexed |
| Korean IME | `language/regionlanguage-korime` | `regionlanguage-korime` | link | `regionlanguage-korime` · Extra | Requires the corresponding input method | Indexed |
| Pinyin IME | `language/regionlanguage-chsime-pinyin` | `regionlanguage-chsime-pinyin` | link | `regionlanguage-chsime-pinyin` · Extra | Requires the corresponding input method | Indexed |
| Pinyin lexicon IME | `language/regionlanguage-chsime-pinyin-domainlexicon` | `regionlanguage-chsime-pinyin-domainlexicon` | link | `regionlanguage-chsime-pinyin-domainlexicon` · Extra | Requires the corresponding input method | Indexed |
| Pinyin keys IME | `language/regionlanguage-chsime-pinyin-keyconfig` | `regionlanguage-chsime-pinyin-keyconfig` | link | `regionlanguage-chsime-pinyin-keyconfig` · Extra | Requires the corresponding input method | Indexed |
| Pinyin user phrases IME | `language/regionlanguage-chsime-pinyin-udp` | `regionlanguage-chsime-pinyin-udp` | link | `regionlanguage-chsime-pinyin-udp` · Extra | Requires the corresponding input method | Indexed |
| Wubi IME | `language/regionlanguage-chsime-wubi` | `regionlanguage-chsime-wubi` | link | `regionlanguage-chsime-wubi` · Extra | Requires the corresponding input method | Indexed |
