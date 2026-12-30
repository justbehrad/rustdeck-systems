# Windows coverage

<!-- catalog:summary:begin -->

**RustDeck Systems 0.3.0** · Windows 11 x64

| Catalog measure | Count | Meaning |
|---|---:|---|
| Entries with English and Persian labels | 476/476 | Includes 19 internal destinations |
| Direct controls | 267/457 | Share of entries excluding internal navigation |
| Information groups | 7 | Read-only system information |
| Manual paths | 4 | Instructions for Windows dialogs |
| Links to Windows Settings | 179 | Includes 69 additional routes |
| Required Windows URI suffixes | 110/110 | Product specification §8 |

<!-- catalog:summary:end -->

The counts come from the [catalog](../crates/catalog/catalog.tsv) and both locale files. Each row represents one searchable entry. A profile, a graph, a network test or a button can have a separate UI action without a catalog row. A direct setting can be unavailable or read-only on a given device. A Windows link opens a destination where the user makes the change.

## Verification scope

- **Catalog.** Regenerate both tables with `python scripts/catalog-docs.py` and check for drift with `python scripts/catalog-docs.py --check`. The generator checks unique IDs, matching locales, group names, required URI suffixes and the distinction between links and other entries. Run `cargo test --locked -p catalog` to exercise the actual search and routing code.
- **Live reads.** On Windows 11 Home x64 build 26300.10251 on 2026-12-29, `live_power_indexes` read 39/39 active plan entries and checked access to their stored options. `live_region_formats` read 9/9 regional preferences. Run `cargo test -p deck-windows --locked -- --ignored --nocapture live_power_indexes live_region_formats` on an interactive Windows account to repeat these read-only checks.
- **Restoration.** No write or rollback run on that local account is claimed for this version. Individual reads, simulated recovery tests and changes on a disposable CI runner provide different evidence. See [QA](qa.md) for environments and outstanding checks. Each external Windows destination still needs verification on the target build.

## Direct controls

- **Power.** The [power APIs](https://learn.microsoft.com/en-us/windows/win32/api/powersetting/) update stored indexes on the active plan, with separate values for plugged-in and battery operation. A different plan blocks a reviewed change or undo. Timeouts use seconds, limited to a day. Zero for hibernation uses the adaptive threshold. The effective behavior of CPU options, PCIe, lid actions, brightness, wake timers and sleep depends on firmware, connected hardware, Modern Standby and organizational policy.
- **Regional formats.** Independent [locale preferences](https://learn.microsoft.com/en-us/windows/win32/intl/locale-information-constants) apply across the account. A change of locale invalidates a reviewed setting. Apps can cache previous formats until reopened. A regional paper preference does not configure a printer.
- **Explorer and account preferences.** Existing windows can need a refresh or reopen. Start, theme, gaming, AutoPlay and typing options depend on the Windows build and available per-user values. Use Windows Settings for custom or missing values.
- **Audio.** Output volume and mute target the selected endpoint. Microphone mute targets the default multimedia recording endpoint and does not capture audio. Changing the endpoint requires a new review.
- **Connectivity.** The WinINet proxy control changes automatic discovery for LAN connections. It does not configure a proxy server, a script URL, credentials or VPN connections. Discovery can change how Windows routes requests. Disabling Wi-Fi or Bluetooth may disconnect a network or input device. Hardware switches, ambiguous adapters, Windows permissions and policy can prevent radio changes.
- **Touchpad.** A compatible precision touchpad and supported Windows build are required. Haptic feedback depends on the device.
- **System parameters.** The [Windows system parameter API](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow) covers pointer behavior, accessibility switches and effects. The notes below describe dependencies that a stored value alone cannot show.

- UI effects, sound captions, keyboard preference and font smoothing affect compatible controls. Some apps implement their own appearance. Hover settings affect controls that honor the Windows defaults.
- Menu and tooltip fading depend on their corresponding animation switches. Window docking, restoring by dragging and vertical expansion require Snap windows.
- Pointer trail lengths of 0 and 1 both disable trails. RustDeck preserves the raw value. Hover activation delay and raising a window take effect when hover activation is enabled. Flash count applies to rejected foreground requests.
- Text contrast affects ClearType rendering. Changing contrast leaves the font smoothing mode untouched. Classic menu styles and gradient title bars depend on support from the application and theme.
- Sticky keys, Toggle keys, Filter keys and Mouse keys share one Windows structure per feature. RustDeck reads the whole structure immediately before writing and changes one switch, so timing, sounds and the other switch stay as they were. Momentary flags for latched modifiers and pressed buttons are never written back.
- Pointer precision is editable only in the two states the Windows mouse control panel writes. With custom acceleration thresholds or hybrid wheel routing, RustDeck shows an error instead of a value and offers no editor.
- Double-click and drag distances are read at 96 DPI because their setters take unscaled pixels. ClickLock hold time needs ClickLock. ClearType needs smooth font edges. Screen saver wait time has no visible effect without a selected screen saver and Windows can refuse the change while the session is locked.
- Confirm input changes such as button swaps and Filter Keys during review. A custom value outside the [setting definitions](../crates/domain/src/settings) cannot be safely restored and can block editing.

## Documentation comparison

The link list follows [Microsoft’s Settings URI reference](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings). Windows may hide a destination or redirect to a parent depending on the installed build, edition, policy or hardware. In particular, choose Advanced display under Display on Windows 11. The browser choice belongs to the user in [Windows Default apps](https://learn.microsoft.com/en-us/windows/apps/develop/windows-integration/default-apps-platform). An accepted launch request confirms only the handoff.

The minimum build appears where the URI reference identifies one for that behavior. A blank condition means there is no extra requirement recorded in this catalog. The project baseline remains Windows 11 x64. No URL parameter is accepted. Additional candidates in the reference are excluded for these reasons.

* Removed, deprecated, or replaced by another page — `backup`, `defaultbrowsersettings`, `gaming-trueplay`, `personalization-glance`, `personalization-navbar`, `privacy-accessoryapps`, `privacy-advertisingid`, `privacy-backgroundapps`, `tabletmode`, `phone`.
* Operational, enrollment, or repair entry points — `workplace-repairtoken`, `signinoptions-launchfaceenrollment`, `signinoptions-launchfingerprintenrollment`, `signinoptions-launchpinenrollment`, `maps-downloadmaps`, `mobile-devices-addphone`, `mobile-devices-addphone-direct`, `signinoptions-launchsecuritykeyenrollment`, `windowsinsider-optin`, `windowsupdate-action`, `windowsupdate-restartoptions`, `windowsupdate-seekerondemand`.
* Aliases or deep links within a catalog page — `colors`, `privacy-general`, `keyboard`, `easeofaccess-colorfilter-adaptivecolorlink`, `easeofaccess-colorfilter-bluelightlink`, `easeofaccess-narrator-isautostartenabled`, `multitasking-sgupdate`.
* Needs a specific app or device argument — `appsfeatures-app`, `sound-properties`.
* Mobile, conditional, or specialized hardware outside the desktop test configuration — `provisioning`, `windowsanywhere`, `controlcenter`, `holographic-audio`, `privacy-holographic-environment`, `holographic-headset`, `holographic-management`, `holographic-startupandesktop`, `proximity`, `privacy-backgroundspatialperception`.

## Catalog matrix

The table describes checked-in routes. The suffix follows `ms-settings:` for Windows links. “Extra” marks a link beyond the supplied minimum. Conditions come from [requirements.tsv](../crates/catalog/requirements.tsv) and the minimum build column. See [the Persian list](features-fa.md) for localized names.

<!-- catalog:matrix:begin -->

| Title | Route | ID | Method | Windows suffix | Condition |
|---|---|---|---|---|---|
| Home | `home` | `home` | nav | — | — |
| Profiles | `profiles` | `profiles` | nav | — | — |
| History | `history` | `history` | nav | — | — |
| Automations | `automations` | `automations` | nav | — | — |
| System | `system` | `system` | nav | — | — |
| Display | `display` | `display` | nav | — | — |
| Audio | `audio` | `audio` | nav | — | — |
| Devices | `devices` | `devices` | nav | — | — |
| Network & internet | `network` | `network` | nav | — | — |
| Personalization | `personalization` | `personalization` | nav | — | — |
| Apps | `apps` | `apps` | nav | — | — |
| Accounts | `accounts` | `accounts` | nav | — | — |
| Time & language | `language` | `language` | nav | — | — |
| Gaming | `gaming` | `gaming` | nav | — | — |
| Accessibility | `accessibility` | `accessibility` | nav | — | — |
| Privacy & security | `privacy` | `privacy` | nav | — | — |
| Windows Update | `updates` | `updates` | nav | — | — |
| Diagnostics | `diagnostics` | `diagnostics` | nav | — | — |
| Preferences | `preferences` | `preferences` | nav | — | — |
| Pointer speed | `devices/mouse` | `mouse.speed` | direct | — | — |
| Locate pointer | `devices/mouse` | `mouse.locate` | direct | — | — |
| Hide pointer while typing | `devices/mouse` | `mouse.hideTyping` | direct | — | — |
| Vertical scrolling | `devices/mouse` | `mouse.lines` | direct | — | — |
| Horizontal scrolling | `devices/mouse` | `mouse.chars` | direct | — | — |
| Key repeat delay | `devices/keyboard` | `keyboard.delay` | direct | — | — |
| Key repeat rate | `devices/keyboard` | `keyboard.rate` | direct | — | — |
| Underline access keys | `devices/keyboard` | `keyboard.cues` | direct | — | — |
| Output volume | `audio/output` | `audio.volume` | direct | — | Requires a connected audio output |
| Mute output | `audio/output` | `audio.mute` | direct | — | Requires a connected audio output |
| Move pointer to default dialog button | `devices/mouse` | `mouse.snap` | direct | — | — |
| ClickLock for dragging | `devices/mouse` | `mouse.clickLock` | direct | — | — |
| Pointer shadow | `devices/mouse` | `mouse.shadow` | direct | — | — |
| Hover delay (ms) | `devices/mouse` | `mouse.hoverTime` | direct | — | — |
| Hover area width (px) | `devices/mouse` | `mouse.hoverWidth` | direct | — | — |
| Hover area height (px) | `devices/mouse` | `mouse.hoverHeight` | direct | — | — |
| Prefer keyboard navigation in supported apps | `devices/keyboard` | `keyboard.preference` | direct | — | — |
| Animation effects in apps | `accessibility/visual` | `accessibility.animations` | direct | — | — |
| Ask apps to caption sounds | `accessibility/visual` | `accessibility.showSounds` | direct | — | — |
| Focus border width (px) | `accessibility/visual` | `accessibility.focusWidth` | direct | — | — |
| Focus border height (px) | `accessibility/visual` | `accessibility.focusHeight` | direct | — | — |
| Notification duration (seconds) | `accessibility/visual` | `accessibility.messageDuration` | direct | — | — |
| Animate drop-down lists | `personalization/effects` | `effects.comboAnimation` | direct | — | — |
| Smooth scrolling in list boxes | `personalization/effects` | `effects.smoothLists` | direct | — | — |
| Animate menus | `personalization/effects` | `effects.menuAnimation` | direct | — | — |
| Fade animated menus instead of sliding | `personalization/effects` | `effects.menuFade` | direct | — | — |
| Fade selected menu items | `personalization/effects` | `effects.selectionFade` | direct | — | — |
| Animate tooltips | `personalization/effects` | `effects.tooltipAnimation` | direct | — | — |
| Fade animated tooltips instead of sliding | `personalization/effects` | `effects.tooltipFade` | direct | — | — |
| Submenu delay (ms) | `personalization/effects` | `effects.menuDelay` | direct | — | — |
| Shadows on supported windows | `personalization/effects` | `effects.dropShadow` | direct | — | — |
| System warning beep | `system/sounds` | `system.beep` | direct | — | — |
| Smooth font edges | `display/text` | `display.smoothing` | direct | — | — |
| Text cursor thickness (px) | `accessibility/visual` | `accessibility.caretWidth` | direct | — | — |
| Snap windows | `system/multitasking` | `system.arrange` | direct | — | — |
| Snap by dragging to a screen edge | `system/multitasking` | `system.dock` | direct | — | — |
| Restore maximized windows by dragging the title bar | `system/multitasking` | `system.dragRestore` | direct | — | — |
| Expand vertically when resizing to a screen edge | `system/multitasking` | `system.snapSize` | direct | — | — |
| Show window contents while dragging | `system/multitasking` | `system.dragContent` | direct | — | — |
| Double-click interval (ms) | `devices/mouse` | `mouse.doubleClickTime` | direct | — | — |
| Pointer trail length (0 or 1 off) | `devices/mouse` | `mouse.trails` | direct | — | — |
| ClearType text contrast | `display/text` | `display.clearTypeContrast` | direct | — | — |
| Activate windows on hover | `system/multitasking` | `system.hoverActivate` | direct | — | — |
| Bring hover-activated windows to front | `system/multitasking` | `system.hoverRaise` | direct | — | — |
| Window activation delay on hover (ms) | `system/multitasking` | `system.hoverDelay` | direct | — | — |
| Taskbar button flash count | `system/multitasking` | `system.flashCount` | direct | — | — |
| Animate minimizing and restoring windows | `personalization/effects` | `effects.windowAnimation` | direct | — | — |
| Wrap long icon labels | `personalization/effects` | `effects.iconWrap` | direct | — | — |
| Flat menus in classic apps | `personalization/effects` | `effects.flatMenus` | direct | — | — |
| Right-align pop-up menus | `personalization/effects` | `effects.rightMenus` | direct | — | — |
| Highlight items on hover | `personalization/effects` | `effects.hotTracking` | direct | — | — |
| Gradient title bars in classic apps | `personalization/effects` | `effects.gradientTitles` | direct | — | — |
| Enhance pointer precision | `devices/mouse` | `mouse.precision` | direct | — | — |
| Swap left and right mouse buttons | `devices/mouse` | `mouse.swapButtons` | direct | — | — |
| Scroll inactive windows on hover | `devices/mouse` | `mouse.hoverScroll` | direct | — | — |
| ClickLock hold time (ms) | `devices/mouse` | `mouse.clickLockTime` | direct | — | — |
| Double-click area width (px) | `devices/mouse` | `mouse.doubleClickWidth` | direct | — | — |
| Double-click area height (px) | `devices/mouse` | `mouse.doubleClickHeight` | direct | — | — |
| Horizontal distance before dragging starts (px) | `devices/mouse` | `mouse.dragWidth` | direct | — | — |
| Vertical distance before dragging starts (px) | `devices/mouse` | `mouse.dragHeight` | direct | — | — |
| Sticky keys | `accessibility/keys` | `accessibility.stickyKeys` | direct | — | — |
| Sticky keys shortcut (Shift five times) | `accessibility/keys` | `accessibility.stickyShortcut` | direct | — | — |
| Toggle keys sounds | `accessibility/keys` | `accessibility.toggleKeys` | direct | — | — |
| Toggle keys shortcut (hold Num Lock) | `accessibility/keys` | `accessibility.toggleShortcut` | direct | — | — |
| Filter keys | `accessibility/keys` | `accessibility.filterKeys` | direct | — | — |
| Filter keys shortcut (hold right Shift) | `accessibility/keys` | `accessibility.filterShortcut` | direct | — | — |
| Mouse keys | `accessibility/keys` | `accessibility.mouseKeys` | direct | — | — |
| Mouse keys shortcut (left Alt + left Shift + Num Lock) | `accessibility/keys` | `accessibility.mouseKeysShortcut` | direct | — | — |
| Hide background images where possible | `accessibility/visual` | `accessibility.hideBackgrounds` | direct | — | — |
| Prefer audio descriptions in videos | `accessibility/visual` | `accessibility.audioDescription` | direct | — | — |
| Use ClearType when smoothing fonts | `display/text` | `display.clearType` | direct | — | — |
| RGB subpixel order for ClearType (off for BGR) | `display/text` | `display.subpixelRgb` | direct | — | — |
| Screen saver wait time (seconds, 0 not set) | `system/screensaver` | `system.screenSaverDelay` | direct | — | — |
| Sticky keys sound for modifier keys | `accessibility/keys` | `accessibility.stickySound` | direct | — | — |
| Lock modifier key when pressed twice | `accessibility/keys` | `accessibility.stickyLock` | direct | — | — |
| Turn off Sticky keys when two keys are pressed together | `accessibility/keys` | `accessibility.stickyTwoKeysOff` | direct | — | — |
| Sound when the Sticky keys shortcut is used | `accessibility/keys` | `accessibility.stickyShortcutSound` | direct | — | — |
| Sound when the Toggle keys shortcut is used | `accessibility/keys` | `accessibility.toggleShortcutSound` | direct | — | — |
| Filter keys click sound | `accessibility/keys` | `accessibility.filterClick` | direct | — | — |
| Sound when the Filter keys shortcut is used | `accessibility/keys` | `accessibility.filterShortcutSound` | direct | — | — |
| Sound when the Mouse keys shortcut is used | `accessibility/keys` | `accessibility.mouseKeysShortcutSound` | direct | — | — |
| Hold Ctrl to speed up and Shift to slow down Mouse keys | `accessibility/keys` | `accessibility.mouseKeysModifiers` | direct | — | — |
| Use Mouse keys when Num Lock is on | `accessibility/keys` | `accessibility.mouseKeysNumLock` | direct | — | — |
| Mouse keys top speed | `accessibility/keys` | `accessibility.mouseKeysSpeed` | direct | — | — |
| Mouse keys time to top speed (ms) | `accessibility/keys` | `accessibility.mouseKeysRamp` | direct | — | — |
| Touch feedback (0 off, 1 on, 2 larger) | `accessibility/touch` | `accessibility.touchFeedback` | direct | — | Requires a touchscreen |
| Turn off screen when plugged in (seconds, 0 never) | `system/power` | `power.screenOffPlugged` | direct | — | — |
| Turn off screen on battery (seconds, 0 never) | `system/power` | `power.screenOffBattery` | direct | — | Requires a battery |
| Sleep when plugged in (seconds, 0 never) | `system/power` | `power.sleepPlugged` | direct | — | — |
| Sleep on battery (seconds, 0 never) | `system/power` | `power.sleepBattery` | direct | — | Requires a battery |
| Windows build | `system` | `info.build` | info | — | — |
| Physical memory | `system` | `info.memory` | info | — | — |
| Free space on system drive | `system` | `info.storage` | info | — | — |
| Power source | `system` | `info.power` | info | — | — |
| Battery level | `system` | `info.battery` | info | — | Requires a battery |
| Connection type | `network` | `info.network` | info | — | — |
| Active displays | `display` | `info.display` | info | — | — |
| Advanced mouse settings | `devices/mouse` | `manual.mouse` | manual | — | — |
| Keyboard repeat settings | `devices/keyboard` | `manual.keyboard` | manual | — | — |
| Classic sound panel | `audio/output` | `manual.audio` | manual | — | — |
| Power plans | `system` | `manual.power` | manual | — | — |
| About this PC | `system/about` | `about` | link | `about` | — |
| Power & battery | `system/powersleep` | `powersleep` | link | `powersleep` | — |
| Energy recommendations | `system/energyrecommendations` | `energyrecommendations` | link | `energyrecommendations` | Requires Windows build 22624 |
| Energy saver | `system/batterysaver` | `batterysaver` | link | `batterysaver` | Requires a battery |
| Battery usage | `system/batterysaver-usagedetails` | `batterysaver-usagedetails` | link | `batterysaver-usagedetails` | Requires a battery |
| Storage | `system/storagesense` | `storagesense` | link | `storagesense` | — |
| Storage Sense | `system/storagepolicies` | `storagepolicies` | link | `storagepolicies` | — |
| Cleanup recommendations | `system/storagerecommendations` | `storagerecommendations` | link | `storagerecommendations` | — |
| Disks & volumes | `system/disksandvolumes` | `disksandvolumes` | link | `disksandvolumes` | — |
| Where new content is saved | `system/savelocations` | `savelocations` | link | `savelocations` | — |
| Notifications | `system/notifications` | `notifications` | link | `notifications` | — |
| Multitasking | `system/multitasking` | `multitasking` | link | `multitasking` | — |
| Clipboard | `system/clipboard` | `clipboard` | link | `clipboard` | — |
| Projecting to this PC | `system/project` | `project` | link | `project` | Requires wireless display support |
| Remote Desktop | `system/remotedesktop` | `remotedesktop` | link | `remotedesktop` | Hosting needs a supported Windows edition |
| Windows activation | `system/activation` | `activation` | link | `activation` | — |
| Troubleshooting | `system/troubleshoot` | `troubleshoot` | link | `troubleshoot` | — |
| Recovery options | `system/recovery` | `recovery` | link | `recovery` | — |
| Display settings | `display/display` | `win.display` | link | `display` | — |
| Advanced display | `display/display-advanced` | `display-advanced` | link | `display-advanced` | — |
| Graphics preferences | `display/display-advancedgraphics` | `display-advancedgraphics` | link | `display-advancedgraphics` | Requires advanced graphics support |
| Night light | `display/nightlight` | `nightlight` | link | `nightlight` | — |
| Sound settings | `audio/sound` | `sound` | link | `sound` | — |
| All sound devices | `audio/sound-devices` | `sound-devices` | link | `sound-devices` | — |
| Volume mixer | `audio/apps-volume` | `apps-volume` | link | `apps-volume` | — |
| Microphone input | `audio/input` | `sound-defaultinputproperties` | link | `sound-defaultinputproperties` | Requires a connected audio input |
| Default audio output | `audio/output` | `sound-defaultoutputproperties` | link | `sound-defaultoutputproperties` | Requires a connected audio output |
| More mouse settings | `devices/mouse` | `mousetouchpad` | link | `mousetouchpad` | — |
| Touchpad | `devices/devices-touchpad` | `devices-touchpad` | link | `devices-touchpad` | Requires a touchpad |
| Bluetooth | `devices/bluetooth` | `bluetooth` | link | `bluetooth` | Requires a Bluetooth adapter |
| Connected devices | `devices/connecteddevices` | `connecteddevices` | link | `connecteddevices` | — |
| Printers & scanners | `devices/printers` | `printers` | link | `printers` | — |
| Cameras | `devices/camera` | `camera` | link | `camera` | Requires a camera · Requires Windows build 22000 |
| Pen & Windows Ink | `devices/pen` | `pen` | link | `pen` | Requires a compatible pen |
| USB devices | `devices/usb` | `usb` | link | `usb` | — |
| AutoPlay | `devices/autoplay` | `autoplay` | link | `autoplay` | — |
| Touch | `devices/devices-touch` | `devices-touch` | link | `devices-touch` | Requires a touchscreen |
| Network status | `network/network-status` | `network-status` | link | `network-status` | — |
| Wi-Fi | `network/network-wifi` | `network-wifi` | link | `network-wifi` | Requires a Wi-Fi adapter |
| Known networks | `network/network-wifisettings` | `network-wifisettings` | link | `network-wifisettings` | Requires a Wi-Fi adapter |
| Ethernet | `network/network-ethernet` | `network-ethernet` | link | `network-ethernet` | Requires an Ethernet adapter |
| VPN | `network/network-vpn` | `network-vpn` | link | `network-vpn` | — |
| Proxy | `network/network-proxy` | `network-proxy` | link | `network-proxy` | — |
| Airplane mode | `network/network-airplanemode` | `network-airplanemode` | link | `network-airplanemode` | — |
| Mobile hotspot | `network/network-mobilehotspot` | `network-mobilehotspot` | link | `network-mobilehotspot` | Requires a Wi-Fi adapter |
| Advanced network settings | `network/network-advancedsettings` | `network-advancedsettings` | link | `network-advancedsettings` | — |
| Cellular & SIM | `network/network-cellular` | `network-cellular` | link | `network-cellular` | Requires a cellular modem |
| Personalization settings | `personalization/personalization` | `win.personalization` | link | `personalization` | — |
| Desktop background | `personalization/personalization-background` | `personalization-background` | link | `personalization-background` | — |
| Colors | `personalization/personalization-colors` | `personalization-colors` | link | `personalization-colors` | — |
| Lock screen | `personalization/lockscreen` | `lockscreen` | link | `lockscreen` | — |
| Start menu | `personalization/personalization-start` | `personalization-start` | link | `personalization-start` | — |
| Taskbar | `personalization/taskbar` | `taskbar` | link | `taskbar` | — |
| Themes | `personalization/themes` | `themes` | link | `themes` | — |
| Fonts | `personalization/fonts` | `fonts` | link | `fonts` | — |
| Installed apps | `apps/appsfeatures` | `appsfeatures` | link | `appsfeatures` | — |
| Default apps | `apps/defaultapps` | `defaultapps` | link | `defaultapps` | — |
| Startup apps | `apps/startupapps` | `startupapps` | link | `startupapps` | — |
| Optional features | `apps/optionalfeatures` | `optionalfeatures` | link | `optionalfeatures` | — |
| Apps for websites | `apps/appsforwebsites` | `appsforwebsites` | link | `appsforwebsites` | — |
| Video playback | `apps/videoplayback` | `videoplayback` | link | `videoplayback` | — |
| Your info | `accounts/yourinfo` | `yourinfo` | link | `yourinfo` | — |
| Sign-in options | `accounts/signinoptions` | `signinoptions` | link | `signinoptions` | — |
| Email & accounts | `accounts/emailandaccounts` | `emailandaccounts` | link | `emailandaccounts` | — |
| Other users | `accounts/otherusers` | `otherusers` | link | `otherusers` | — |
| Access work or school | `accounts/workplace` | `workplace` | link | `workplace` | — |
| Windows backup | `accounts/sync` | `sync` | link | `sync` | — |
| Date & time | `language/dateandtime` | `dateandtime` | link | `dateandtime` | — |
| Language & region | `language/regionlanguage` | `regionlanguage` | link | `regionlanguage` | — |
| Regional format | `language/regionformatting` | `regionformatting` | link | `regionformatting` | — |
| Typing | `language/typing` | `typing` | link | `typing` | — |
| Advanced keyboard settings | `devices/keyboard` | `keyboard-advanced` | link | `keyboard-advanced` | — |
| Speech settings | `language/speech` | `speech` | link | `speech` | — |
| Game Bar | `gaming/gaming-gamebar` | `gaming-gamebar` | link | `gaming-gamebar` | — |
| Captures | `gaming/gaming-gamedvr` | `gaming-gamedvr` | link | `gaming-gamedvr` | — |
| Game Mode | `gaming/gaming-gamemode` | `gaming-gamemode` | link | `gaming-gamemode` | — |
| Text size | `accessibility/easeofaccess-display` | `easeofaccess-display` | link | `easeofaccess-display` | — |
| Visual effects | `accessibility/easeofaccess-visualeffects` | `easeofaccess-visualeffects` | link | `easeofaccess-visualeffects` | — |
| Mouse pointer & touch | `accessibility/easeofaccess-mousepointer` | `easeofaccess-mousepointer` | link | `easeofaccess-mousepointer` | — |
| Magnifier | `accessibility/easeofaccess-magnifier` | `easeofaccess-magnifier` | link | `easeofaccess-magnifier` | — |
| Color filters | `accessibility/easeofaccess-colorfilter` | `easeofaccess-colorfilter` | link | `easeofaccess-colorfilter` | — |
| Contrast themes | `accessibility/easeofaccess-highcontrast` | `easeofaccess-highcontrast` | link | `easeofaccess-highcontrast` | — |
| Narrator | `accessibility/easeofaccess-narrator` | `easeofaccess-narrator` | link | `easeofaccess-narrator` | — |
| Audio accessibility | `accessibility/easeofaccess-audio` | `easeofaccess-audio` | link | `easeofaccess-audio` | — |
| Captions | `accessibility/easeofaccess-closedcaptioning` | `easeofaccess-closedcaptioning` | link | `easeofaccess-closedcaptioning` | — |
| Keyboard accessibility | `accessibility/easeofaccess-keyboard` | `easeofaccess-keyboard` | link | `easeofaccess-keyboard` | — |
| Mouse keys | `accessibility/easeofaccess-mouse` | `easeofaccess-mouse` | link | `easeofaccess-mouse` | — |
| General privacy | `privacy/privacy` | `win.privacy` | link | `privacy` | — |
| Windows Security | `privacy/windowsdefender` | `windowsdefender` | link | `windowsdefender` | — |
| Device encryption | `privacy/deviceencryption` | `deviceencryption` | link | `deviceencryption` | Requires device encryption support |
| Find my device | `privacy/findmydevice` | `findmydevice` | link | `findmydevice` | — |
| Location access | `privacy/privacy-location` | `privacy-location` | link | `privacy-location` | — |
| Camera access | `privacy/privacy-webcam` | `privacy-webcam` | link | `privacy-webcam` | — |
| Microphone access | `privacy/privacy-microphone` | `privacy-microphone` | link | `privacy-microphone` | — |
| Notification access | `privacy/privacy-notifications` | `privacy-notifications` | link | `privacy-notifications` | — |
| Account info access | `privacy/privacy-accountinfo` | `privacy-accountinfo` | link | `privacy-accountinfo` | — |
| Contacts access | `privacy/privacy-contacts` | `privacy-contacts` | link | `privacy-contacts` | — |
| Calendar access | `privacy/privacy-calendar` | `privacy-calendar` | link | `privacy-calendar` | — |
| Documents access | `privacy/privacy-documents` | `privacy-documents` | link | `privacy-documents` | — |
| Downloads access | `privacy/privacy-downloadsfolder` | `privacy-downloadsfolder` | link | `privacy-downloadsfolder` | — |
| Pictures access | `privacy/privacy-pictures` | `privacy-pictures` | link | `privacy-pictures` | — |
| Videos access | `privacy/privacy-videos` | `privacy-videos` | link | `privacy-videos` | — |
| Diagnostics & feedback | `privacy/privacy-feedback` | `privacy-feedback` | link | `privacy-feedback` | — |
| Search permissions | `privacy/search-permissions` | `search-permissions` | link | `search-permissions` | — |
| Check Windows Update settings | `updates/windowsupdate` | `windowsupdate` | link | `windowsupdate` | — |
| Update history | `updates/windowsupdate-history` | `windowsupdate-history` | link | `windowsupdate-history` | — |
| Active hours | `updates/windowsupdate-activehours` | `windowsupdate-activehours` | link | `windowsupdate-activehours` | — |
| Advanced update options | `updates/windowsupdate-options` | `windowsupdate-options` | link | `windowsupdate-options` | — |
| Optional updates | `updates/windowsupdate-optionalupdates` | `windowsupdate-optionalupdates` | link | `windowsupdate-optionalupdates` | — |
| Delivery Optimization | `updates/delivery-optimization` | `delivery-optimization` | link | `delivery-optimization` | — |
| Organization provisioning packages | `accounts/workplace-provisioning` | `workplace-provisioning` | link | `workplace-provisioning` · Extra | Requires organizational configuration |
| Kiosk settings | `accounts/assignedaccess` | `assignedaccess` | link | `assignedaccess` · Extra | Requires a compatible Windows edition |
| Dynamic lock | `accounts/signinoptions-dynamiclock` | `signinoptions-dynamiclock` | link | `signinoptions-dynamiclock` · Extra | Requires a Bluetooth adapter |
| Family group | `accounts/family-group` | `family-group` | link | `family-group` · Extra | — |
| Offline maps | `apps/maps` | `maps` | link | `maps` · Extra | May be unavailable on newer builds |
| Pen shortcut button | `devices/pen-button` | `pen-button` | link | `pen-button` · Extra | Requires a compatible pen |
| Hardware keyboard suggestions | `language/devicestyping-hwkbtextsuggestions` | `devicestyping-hwkbtextsuggestions` | link | `devicestyping-hwkbtextsuggestions` · Extra | — |
| Surface Dial | `devices/wheel` | `wheel` | link | `wheel` · Extra | Requires a paired Surface Dial |
| Mobile devices | `devices/mobile-devices` | `mobile-devices` | link | `mobile-devices` · Extra | — |
| Eye control | `accessibility/easeofaccess-eyecontrol` | `easeofaccess-eyecontrol` | link | `easeofaccess-eyecontrol` · Extra | Requires an eye tracker |
| Hearing devices | `accessibility/easeofaccess-hearingaids` | `easeofaccess-hearingaids` | link | `easeofaccess-hearingaids` · Extra | Requires compatible hearing devices · Requires Windows build 26100 |
| Voice access | `accessibility/easeofaccess-speechrecognition` | `easeofaccess-speechrecognition` | link | `easeofaccess-speechrecognition` · Extra | — |
| Text cursor | `accessibility/easeofaccess-cursor` | `easeofaccess-cursor` | link | `easeofaccess-cursor` · Extra | — |
| App extensions | `apps/extras` | `extras` | link | `extras` · Extra | Requires a compatible app |
| Xbox mode | `gaming/gaming-fullscreen` | `gaming-fullscreen` | link | `gaming-fullscreen` · Extra | Requires a compatible app |
| Silence notifications during games | `gaming/quietmomentsgame` | `quietmomentsgame` | link | `quietmomentsgame` · Extra | — |
| Dial-up connections | `network/network-dialup` | `network-dialup` | link | `network-dialup` · Extra | — |
| DirectAccess | `network/network-directaccess` | `network-directaccess` | link | `network-directaccess` · Extra | Requires organizational configuration |
| Wi-Fi provisioning | `network/wifi-provisioning` | `wifi-provisioning` | link | `wifi-provisioning` · Extra | Requires organizational configuration |
| Start menu folders | `personalization/personalization-start-places` | `personalization-start-places` | link | `personalization-start-places` · Extra | — |
| Copilot key preferences | `personalization/personalization-textinput-copilot-hardwarekey` | `personalization-textinput-copilot-hardwarekey` | link | `personalization-textinput-copilot-hardwarekey` · Extra | Requires a compatible keyboard |
| Dynamic lighting | `personalization/personalization-lighting` | `personalization-lighting` | link | `personalization-lighting` · Extra | Requires compatible lighting equipment |
| Text input themes | `personalization/personalization-textinput` | `personalization-textinput` | link | `personalization-textinput` · Extra | — |
| Touch keyboard | `personalization/personalization-touchkeyboard` | `personalization-touchkeyboard` | link | `personalization-touchkeyboard` · Extra | Requires a touchscreen |
| Device usage | `personalization/deviceusage` | `deviceusage` | link | `deviceusage` · Extra | — |
| Activity history | `privacy/privacy-activityhistory` | `privacy-activityhistory` | link | `privacy-activityhistory` · Extra | — |
| App diagnostics access | `privacy/privacy-appdiagnostics` | `privacy-appdiagnostics` | link | `privacy-appdiagnostics` · Extra | — |
| Automatic file downloads | `privacy/privacy-automaticfiledownloads` | `privacy-automaticfiledownloads` | link | `privacy-automaticfiledownloads` · Extra | — |
| Call history access | `privacy/privacy-callhistory` | `privacy-callhistory` | link | `privacy-callhistory` · Extra | — |
| Email access | `privacy/privacy-email` | `privacy-email` | link | `privacy-email` · Extra | — |
| Eye tracker access | `privacy/privacy-eyetracker` | `privacy-eyetracker` | link | `privacy-eyetracker` · Extra | Requires an eye tracker |
| File system access | `privacy/privacy-broadfilesystemaccess` | `privacy-broadfilesystemaccess` | link | `privacy-broadfilesystemaccess` · Extra | — |
| Screen capture access | `privacy/privacy-graphicscaptureprogrammatic` | `privacy-graphicscaptureprogrammatic` | link | `privacy-graphicscaptureprogrammatic` · Extra | — |
| Screenshot borders | `privacy/privacy-graphicscapturewithoutborder` | `privacy-graphicscapturewithoutborder` | link | `privacy-graphicscapturewithoutborder` · Extra | — |
| Inking and typing privacy | `privacy/privacy-speechtyping` | `privacy-speechtyping` | link | `privacy-speechtyping` · Extra | — |
| Messaging access | `privacy/privacy-messaging` | `privacy-messaging` | link | `privacy-messaging` · Extra | — |
| Motion sensor access | `privacy/privacy-motion` | `privacy-motion` | link | `privacy-motion` · Extra | Requires a motion sensor |
| Music library access | `privacy/privacy-musiclibrary` | `privacy-musiclibrary` | link | `privacy-musiclibrary` · Extra | — |
| Other device access | `privacy/privacy-customdevices` | `privacy-customdevices` | link | `privacy-customdevices` · Extra | — |
| Phone call access | `privacy/privacy-phonecalls` | `privacy-phonecalls` | link | `privacy-phonecalls` · Extra | — |
| Wireless radio access | `privacy/privacy-radios` | `privacy-radios` | link | `privacy-radios` · Extra | — |
| Online speech recognition | `privacy/privacy-speech` | `privacy-speech` | link | `privacy-speech` · Extra | — |
| Task access | `privacy/privacy-tasks` | `privacy-tasks` | link | `privacy-tasks` · Extra | — |
| Voice activation | `privacy/privacy-voiceactivation` | `privacy-voiceactivation` | link | `privacy-voiceactivation` · Extra | — |
| Windows Search | `privacy/search` | `search` | link | `search` · Extra | — |
| Search details | `privacy/search-moredetails` | `search-moredetails` | link | `search-moredetails` · Extra | — |
| Battery saver preferences | `system/batterysaver-settings` | `batterysaver-settings` | link | `batterysaver-settings` · Extra | Requires a battery |
| Screen rotation | `display/screenrotation` | `screenrotation` | link | `screenrotation` · Extra | Requires a motion sensor |
| Silence notifications during projection | `system/quietmomentspresentation` | `quietmomentspresentation` | link | `quietmomentspresentation` · Extra | — |
| Schedule quiet hours | `system/quietmomentsscheduled` | `quietmomentsscheduled` | link | `quietmomentsscheduled` · Extra | — |
| Do not disturb rules | `system/quiethours` | `quiethours` | link | `quiethours` · Extra | — |
| Default graphics settings | `display/display-advancedgraphics-default` | `display-advancedgraphics-default` | link | `display-advancedgraphics-default` · Extra | Requires advanced graphics support |
| Share across devices | `apps/crossdevice` | `crossdevice` | link | `crossdevice` · Extra | — |
| Presence sensing | `privacy/presence` | `presence` | link | `presence` · Extra | Requires a presence sensor · Requires Windows build 22624 |
| Delivery activity monitor | `updates/delivery-optimization-activity` | `delivery-optimization-activity` | link | `delivery-optimization-activity` · Extra | — |
| Advanced delivery options | `updates/delivery-optimization-advanced` | `delivery-optimization-advanced` | link | `delivery-optimization-advanced` · Extra | — |
| Developer settings | `system/developers` | `developers` | link | `developers` · Extra | — |
| Windows Insider Program | `updates/windowsinsider` | `windowsinsider` | link | `windowsinsider` · Extra | Requires Windows Insider enrollment |
| Japanese IME | `language/regionlanguage-jpnime` | `regionlanguage-jpnime` | link | `regionlanguage-jpnime` · Extra | Requires the corresponding input method |
| Bopomofo IME | `language/regionlanguage-bpmfime` | `regionlanguage-bpmfime` | link | `regionlanguage-bpmfime` · Extra | Requires the corresponding input method |
| Cangjie IME | `language/regionlanguage-cangjieime` | `regionlanguage-cangjieime` | link | `regionlanguage-cangjieime` · Extra | Requires the corresponding input method |
| Wubi user phrases IME | `language/regionlanguage-chsime-wubi-udp` | `regionlanguage-chsime-wubi-udp` | link | `regionlanguage-chsime-wubi-udp` · Extra | Requires the corresponding input method |
| Quick IME | `language/regionlanguage-quickime` | `regionlanguage-quickime` | link | `regionlanguage-quickime` · Extra | Requires the corresponding input method |
| Korean IME | `language/regionlanguage-korime` | `regionlanguage-korime` | link | `regionlanguage-korime` · Extra | Requires the corresponding input method |
| Pinyin IME | `language/regionlanguage-chsime-pinyin` | `regionlanguage-chsime-pinyin` | link | `regionlanguage-chsime-pinyin` · Extra | Requires the corresponding input method |
| Pinyin lexicon IME | `language/regionlanguage-chsime-pinyin-domainlexicon` | `regionlanguage-chsime-pinyin-domainlexicon` | link | `regionlanguage-chsime-pinyin-domainlexicon` · Extra | Requires the corresponding input method |
| Pinyin keys IME | `language/regionlanguage-chsime-pinyin-keyconfig` | `regionlanguage-chsime-pinyin-keyconfig` | link | `regionlanguage-chsime-pinyin-keyconfig` · Extra | Requires the corresponding input method |
| Pinyin user phrases IME | `language/regionlanguage-chsime-pinyin-udp` | `regionlanguage-chsime-pinyin-udp` | link | `regionlanguage-chsime-pinyin-udp` · Extra | Requires the corresponding input method |
| Wubi IME | `language/regionlanguage-chsime-wubi` | `regionlanguage-chsime-wubi` | link | `regionlanguage-chsime-wubi` · Extra | Requires the corresponding input method |
| Dark mode for apps | `personalization/theme` | `theme.appsDark` | direct | — | Available once the option was changed in Windows |
| Dark mode for Windows | `personalization/theme` | `theme.systemDark` | direct | — | Available once the option was changed in Windows |
| Windows transparency effects | `personalization/theme` | `theme.transparent` | direct | — | Available once the option was changed in Windows |
| Accent color on title bars and borders | `personalization/theme` | `theme.titleAccent` | direct | — | Available once the option was changed in Windows |
| Start menu layout | `personalization/start` | `start.layout` | direct | — | Available once the option was changed in Windows |
| Start tips and recommendations | `personalization/start` | `start.recommendations` | direct | — | Available once the option was changed in Windows |
| Show all pins in Start | `personalization/start` | `start.allPins` | direct | — | Available once the option was changed in Windows |
| Game Mode | `gaming/gaming` | `gaming.mode` | direct | — | Available once the option was changed in Windows |
| Open Game Bar with a controller | `gaming/gaming` | `gaming.controller` | direct | — | Available once the option was changed in Windows |
| Capitalize the first letter | `language/typing` | `typing.capitalize` | direct | — | Available once the option was changed in Windows |
| Insert period with double space | `language/typing` | `typing.period` | direct | — | Available once the option was changed in Windows |
| Correct misspelled words | `language/typing` | `typing.autocorrect` | direct | — | Available once the option was changed in Windows |
| Show voice typing key | `language/typing` | `typing.dictationKey` | direct | — | Available once the option was changed in Windows |
| Multilingual text suggestions | `language/typing` | `typing.multilingual` | direct | — | Available once the option was changed in Windows |
| Touch keyboard key backgrounds | `language/typing` | `typing.keyBackground` | direct | — | Available once the option was changed in Windows |
| Touch keyboard label size | `language/typing` | `typing.keySize` | direct | — | Available once the option was changed in Windows |
| AutoPlay for media and devices | `devices/autoplay` | `autoplay.media` | direct | — | Available once the option was changed in Windows |
| Locked screen timeout when plugged in (seconds) | `system/power` | `power.lockDisplayPlugged` | direct | — | — |
| Locked screen timeout on battery (seconds) | `system/power` | `power.lockDisplayBattery` | direct | — | Requires a battery |
| Dim display when plugged in (seconds, 0 never) | `system/power` | `power.dimAfterPlugged` | direct | — | — |
| Dim display on battery (seconds, 0 never) | `system/power` | `power.dimAfterBattery` | direct | — | Requires a battery |
| Dimmed display brightness when plugged in (%) | `system/power` | `power.dimBrightnessPlugged` | direct | — | — |
| Dimmed display brightness on battery (%) | `system/power` | `power.dimBrightnessBattery` | direct | — | Requires a battery |
| Extend display timeout after activity when plugged in | `system/power` | `power.adaptiveDisplayPlugged` | direct | — | — |
| Extend display timeout after activity on battery | `system/power` | `power.adaptiveDisplayBattery` | direct | — | Requires a battery |
| Adjust brightness using ambient light when plugged in | `system/power` | `power.adaptiveBrightnessPlugged` | direct | — | — |
| Adjust brightness using ambient light on battery | `system/power` | `power.adaptiveBrightnessBattery` | direct | — | Requires a battery |
| Disk idle timeout when plugged in (seconds, 0 never) | `system/power` | `power.diskIdlePlugged` | direct | — | — |
| Disk idle timeout on battery (seconds, 0 never) | `system/power` | `power.diskIdleBattery` | direct | — | Requires a battery |
| Hibernate after sleep when plugged in (seconds, 0 adaptive) | `system/power` | `power.hibernateAfterPlugged` | direct | — | — |
| Hibernate after sleep on battery (seconds, 0 adaptive) | `system/power` | `power.hibernateAfterBattery` | direct | — | Requires a battery |
| Wake timers when plugged in | `system/power` | `power.wakeTimersPlugged` | direct | — | — |
| Wake timers on battery | `system/power` | `power.wakeTimersBattery` | direct | — | Requires a battery |
| PCI Express link power saving when plugged in | `system/power` | `power.pcieSavingsPlugged` | direct | — | — |
| PCI Express link power saving on battery | `system/power` | `power.pcieSavingsBattery` | direct | — | Requires a battery |
| Minimum processor state when plugged in (%) | `system/power` | `power.cpuMinPlugged` | direct | — | — |
| Minimum processor state on battery (%) | `system/power` | `power.cpuMinBattery` | direct | — | Requires a battery |
| Maximum processor state when plugged in (%) | `system/power` | `power.cpuMaxPlugged` | direct | — | — |
| Maximum processor state on battery (%) | `system/power` | `power.cpuMaxBattery` | direct | — | Requires a battery |
| CPU energy preference when plugged in (0 performance, 100 efficiency) | `system/power` | `power.cpuEnergyPlugged` | direct | — | — |
| CPU energy preference on battery (0 performance, 100 efficiency) | `system/power` | `power.cpuEnergyBattery` | direct | — | Requires a battery |
| Processor boost mode when plugged in | `system/power` | `power.cpuBoostPlugged` | direct | — | — |
| Processor boost mode on battery | `system/power` | `power.cpuBoostBattery` | direct | — | Requires a battery |
| Lid close action when plugged in | `system/power` | `power.lidClosePlugged` | direct | — | — |
| Lid close action on battery | `system/power` | `power.lidCloseBattery` | direct | — | Requires a battery |
| Power button action when plugged in | `system/power` | `power.powerButtonPlugged` | direct | — | — |
| Power button action on battery | `system/power` | `power.powerButtonBattery` | direct | — | Requires a battery |
| Sleep button action when plugged in | `system/power` | `power.sleepButtonPlugged` | direct | — | — |
| Sleep button action on battery | `system/power` | `power.sleepButtonBattery` | direct | — | Requires a battery |
| Energy saver brightness scale when plugged in (%) | `system/power` | `power.saverBrightnessPlugged` | direct | — | — |
| Energy saver brightness scale on battery (%) | `system/power` | `power.saverBrightnessBattery` | direct | — | Requires a battery |
| Energy saver threshold on battery (%) | `system/power` | `power.saverThresholdBattery` | direct | — | Requires a battery |
| Show file name extensions | `apps/explorer` | `explorer.showExtensions` | direct | — | — |
| Show hidden files and folders | `apps/explorer` | `explorer.showHidden` | direct | — | — |
| Use checkboxes to select items | `apps/explorer` | `explorer.checkboxes` | direct | — | — |
| Show thumbnail previews | `apps/explorer` | `explorer.thumbnails` | direct | — | — |
| Show file icons on thumbnails | `apps/explorer` | `explorer.typeOverlay` | direct | — | — |
| Show file and folder descriptions on hover | `apps/explorer` | `explorer.infoTips` | direct | — | — |
| Show the File Explorer status bar | `apps/explorer` | `explorer.statusBar` | direct | — | — |
| Color compressed and encrypted file names | `apps/explorer` | `explorer.colorNames` | direct | — | — |
| Launch folder windows in a separate process | `apps/explorer` | `explorer.separateProcess` | direct | — | — |
| Confirm before moving items to the Recycle Bin | `apps/explorer` | `explorer.confirmRecycle` | direct | — | — |
| Show desktop icons | `personalization/desktop` | `desktop.showIcons` | direct | — | — |
| Automatically hide the taskbar | `personalization/taskbar` | `taskbar.autoHide` | direct | — | — |
| Leave touchpad on when a mouse is connected | `devices/touchpad` | `touchpad.keepActive` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Haptic feedback | `devices/touchpad` | `touchpad.feedback` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Tap to click | `devices/touchpad` | `touchpad.tap` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Double tap and drag | `devices/touchpad` | `touchpad.tapDrag` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Two-finger tap to right-click | `devices/touchpad` | `touchpad.twoTap` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Lower corner for right-click | `devices/touchpad` | `touchpad.rightZone` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Follow mouse acceleration | `devices/touchpad` | `touchpad.acceleration` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Two-finger scroll | `devices/touchpad` | `touchpad.scroll` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Pinch to zoom | `devices/touchpad` | `touchpad.zoom` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Reverse scrolling direction | `devices/touchpad` | `touchpad.reverse` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Touchpad sensitivity | `devices/touchpad` | `touchpad.sensitivity` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Touchpad cursor speed | `devices/touchpad` | `touchpad.speed` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Mute default microphone | `audio/input` | `microphone.mute` | direct | — | — |
| Automatically detect LAN proxy settings | `network/proxy` | `proxy.autoDetect` | direct | — | — |
| First day of the week | `language/regionformatting` | `region.firstDay` | direct | — | — |
| First week of the year | `language/regionformatting` | `region.firstWeek` | direct | — | — |
| Measurement system | `language/regionformatting` | `region.measurement` | direct | — | — |
| Regional paper size | `language/regionformatting` | `region.paper` | direct | — | — |
| Decimal places for numbers | `language/regionformatting` | `region.numberDigits` | direct | — | — |
| Decimal places for currency | `language/regionformatting` | `region.currencyDigits` | direct | — | — |
| Show a leading zero for decimals | `language/regionformatting` | `region.leadingZero` | direct | — | — |
| Negative number format | `language/regionformatting` | `region.negativeFormat` | direct | — | — |
| Digit substitution in supported apps | `language/regionformatting` | `region.digitShape` | direct | — | — |
| Plan brightness when plugged in (%) | `display/brightness` | `power.brightnessPlugged` | direct | — | — |
| Plan brightness on battery (%) | `display/brightness` | `power.brightnessBattery` | direct | — | Requires a battery |
| Wi-Fi radio | `network/wifi` | `radio.wifi` | direct | — | Requires a Wi-Fi adapter |
| Bluetooth radio | `devices/bluetooth` | `radio.bluetooth` | direct | — | Requires a Bluetooth adapter |
| Text cursor blink time (ms, 0 never) | `accessibility/visual` | `accessibility.caretBlink` | direct | — | — |
| Time to hold a key before it counts (ms) | `accessibility/timing` | `accessibility.slowKeysTime` | direct | — | — |
| Filter keys delay before a held key repeats (ms) | `accessibility/timing` | `accessibility.repeatKeysDelay` | direct | — | — |
| Filter keys time between repeats (ms) | `accessibility/timing` | `accessibility.repeatKeysRate` | direct | — | — |
| Ignore a repeated press of the same key within (ms) | `accessibility/timing` | `accessibility.bounceKeysTime` | direct | — | Only while bounce keys is in use |
| Turn off accessibility keys when idle | `accessibility/timing` | `accessibility.timeout` | direct | — | — |
| Idle time before accessibility keys turn off (minutes) | `accessibility/timing` | `accessibility.timeoutMinutes` | direct | — | — |
| Sound when accessibility keys turn off by themselves | `accessibility/timing` | `accessibility.timeoutSound` | direct | — | — |
| Visual alerts for sounds | `accessibility/sound` | `accessibility.visualAlert` | direct | — | — |
| What flashes for visual alerts | `accessibility/sound` | `accessibility.visualAlertStyle` | direct | — | — |
| High contrast theme | `accessibility/contrast` | `accessibility.contrast` | direct | — | — |
| Contrast theme shortcut (left Alt + left Shift + Print Screen) | `accessibility/contrast` | `accessibility.contrastShortcut` | direct | — | — |
| Ask before the shortcut changes the contrast theme | `accessibility/contrast` | `accessibility.contrastConfirm` | direct | — | — |
| Sound when the contrast theme shortcut is used | `accessibility/contrast` | `accessibility.contrastSound` | direct | — | — |
| Visual feedback for touch gestures | `accessibility/touch` | `accessibility.gestureFeedback` | direct | — | Requires a touchscreen |
| Separate input language for each app window | `language/typing` | `keyboard.perWindowInput` | direct | — | — |
| Use the desktop language bar | `language/typing` | `keyboard.languageBar` | direct | — | — |
| Show visual effects when using a pen | `devices/pen` | `pen.visualEffects` | direct | — | Requires a compatible pen |
| Show a cursor when using a pen | `devices/pen` | `pen.cursor` | direct | — | Requires a compatible pen |
| Keep apps from taking focus after you type or click (ms) | `system/multitasking` | `system.focusProtection` | direct | — | — |
| Width of window borders for resizing | `system/multitasking` | `system.borderWidth` | direct | — | — |
| Time before an app counts as not responding (ms) | `system/unresponsive` | `system.hungAppTime` | direct | — | — |
| Wait for apps to close at shutdown (ms) | `system/unresponsive` | `system.closeAppTime` | direct | — | — |
| Turn on the screen saver | `system/screensaver` | `system.screenSaver` | direct | — | Requires a screen saver wait time |
| Ask for sign-in when the screen saver ends | `system/screensaver` | `system.screenSaverLock` | direct | — | — |
| Ignore simulated input for the screen saver timer | `system/screensaver` | `system.ignoreSimulatedInput` | direct | — | — |
| Horizontal desktop icon spacing (px) | `personalization/desktop` | `effects.iconSpacingX` | direct | — | — |
| Vertical desktop icon spacing (px) | `personalization/desktop` | `effects.iconSpacingY` | direct | — | — |
| Haptic feedback strength (%) | `devices/touchpad` | `touchpad.feedbackStrength` | direct | — | Requires a haptic touchpad · Requires Windows build 26027 |
| Touchpad click sensitivity (%) | `devices/touchpad` | `touchpad.clickForce` | direct | — | Requires a haptic touchpad · Requires Windows build 26027 |
| Width of the right-click corner (%, 0 device default) | `devices/touchpad` | `touchpad.zoneWidth` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Height of the right-click corner (%, 0 device default) | `devices/touchpad` | `touchpad.zoneHeight` | direct | — | Requires a touchpad · Requires Windows build 26027 |
| Accent color on Start and taskbar (dark Windows mode) | `personalization/theme` | `theme.taskbarAccent` | direct | — | Available once the option was changed in Windows |
| Pick the accent color from my background | `personalization/theme` | `theme.autoAccent` | direct | — | Available once the option was changed in Windows |
| Show recently added apps in Start | `personalization/start` | `start.recentApps` | direct | — | Available once the option was changed in Windows |
| Recent files in Start, File Explorer and jump lists | `personalization/start` | `start.recentFiles` | direct | — | Available once the option was changed in Windows |
| Taskbar alignment (may need a new sign-in) | `personalization/taskbar` | `taskbar.alignment` | direct | — | Available once changed in Windows, may show after the next sign-in |
| Combine taskbar buttons and hide labels | `personalization/taskbar` | `taskbar.combine` | direct | — | Available once the option was changed in Windows |
| Task view button on the taskbar | `personalization/taskbar` | `taskbar.taskView` | direct | — | Available once the option was changed in Windows |
| Show recent searches when hovering over the search icon | `personalization/taskbar` | `taskbar.searchHover` | direct | — | Available once the option was changed in Windows |
| Badges on taskbar apps | `personalization/taskbar` | `taskbar.badges` | direct | — | Available once the option was changed in Windows |
| Flashing on taskbar apps | `personalization/taskbar` | `taskbar.flashing` | direct | — | Available once the option was changed in Windows |
| Share any window from the taskbar | `personalization/taskbar` | `taskbar.shareWindow` | direct | — | Available once the option was changed in Windows |
| Show the desktop from the far corner of the taskbar | `personalization/taskbar` | `taskbar.showDesktop` | direct | — | Available once the option was changed in Windows |
| Show the taskbar on all displays | `personalization/taskbar` | `taskbar.allDisplays` | direct | — | Available once changed in Windows, needs several displays |
| Where to show taskbar apps on several displays | `personalization/taskbar` | `taskbar.otherDisplays` | direct | — | Available once changed in Windows, needs several displays |
| Combine buttons on the taskbars of other displays | `personalization/taskbar` | `taskbar.combineOther` | direct | — | Available once changed in Windows, needs several displays |
| Fit of the desktop background | `personalization/desktop` | `desktop.wallpaperFit` | direct | — | — |
| Change the background picture every | `personalization/desktop` | `desktop.slideshowInterval` | direct | — | Requires a slide show as the desktop background |
| Shuffle the background pictures | `personalization/desktop` | `desktop.slideshowShuffle` | direct | — | Requires a slide show as the desktop background |
| Show protected operating system files | `apps/explorer` | `explorer.showProtected` | direct | — | — |
| Open items with a single click | `apps/explorer` | `explorer.singleClick` | direct | — | — |
| Notify me about USB problems | `devices/usb` | `devices.usbErrors` | direct | — | Available once the option was changed in Windows |
| Notify me when the PC charges slowly over USB | `devices/usb` | `devices.weakCharger` | direct | — | Available once the option was changed in Windows |
| Calendar type | `language/regionformatting` | `region.calendar` | direct | — | — |
| Use the 24-hour clock | `language/regionformatting` | `region.clock24` | direct | — | — |
| Decimal symbol | `language/regionformatting` | `region.decimalSymbol` | direct | — | — |
| Digit grouping symbol | `language/regionformatting` | `region.groupSymbol` | direct | — | — |
| Digit grouping for numbers | `language/regionformatting` | `region.numberGrouping` | direct | — | — |
| List separator | `language/regionformatting` | `region.listSeparator` | direct | — | — |
| Positive currency format | `language/regionformatting` | `region.currencyFormat` | direct | — | — |
| Negative currency format | `language/regionformatting` | `region.negativeCurrency` | direct | — | — |
| Currency decimal symbol | `language/regionformatting` | `region.currencyDecimalSymbol` | direct | — | — |
| Currency digit grouping symbol | `language/regionformatting` | `region.currencyGroupSymbol` | direct | — | — |
| Digit grouping for currency | `language/regionformatting` | `region.currencyGrouping` | direct | — | — |
| Negative sign symbol | `language/regionformatting` | `region.negativeSign` | direct | — | — |
| Power mode when plugged in | `system/power` | `power.modePlugged` | direct | — | — |
| Power mode on battery | `system/power` | `power.modeBattery` | direct | — | Requires a battery |
| Active power plan | `system/power` | `power.plan` | direct | — | — |
| Allow hybrid sleep when plugged in | `system/power` | `power.hybridSleepPlugged` | direct | — | — |
| Allow hybrid sleep on battery | `system/power` | `power.hybridSleepBattery` | direct | — | Requires a battery |
| Sleep again after an automatic wake when plugged in (seconds) | `system/power` | `power.unattendedSleepPlugged` | direct | — | — |
| Sleep again after an automatic wake on battery (seconds) | `system/power` | `power.unattendedSleepBattery` | direct | — | Requires a battery |
| Let media apps use away mode when plugged in | `system/power` | `power.awayModePlugged` | direct | — | — |
| Let media apps use away mode on battery | `system/power` | `power.awayModeBattery` | direct | — | Requires a battery |
| Low battery level (%) | `system/power` | `power.lowLevelBattery` | direct | — | Requires a battery |
| Low battery action | `system/power` | `power.lowActionBattery` | direct | — | Requires a battery |
| Notify when the battery is low | `system/power` | `power.lowNoticeBattery` | direct | — | Requires a battery |
| Critical battery level (%) | `system/power` | `power.criticalLevelBattery` | direct | — | Requires a battery |
| Critical battery action | `system/power` | `power.criticalActionBattery` | direct | — | Requires a battery |
| System cooling policy when plugged in | `system/energy` | `power.coolingPlugged` | direct | — | — |
| System cooling policy on battery | `system/energy` | `power.coolingBattery` | direct | — | Requires a battery |
| Main display brightness (%) | `display/screen` | `screen.brightness` | direct | — | — |
| Use the saved proxy server | `network/proxy` | `proxy.server` | direct | — | Requires an address saved in the Windows proxy settings |
| Use the saved proxy setup script | `network/proxy` | `proxy.script` | direct | — | Requires an address saved in the Windows proxy settings |
| Default microphone volume (%) | `audio/input` | `microphone.volume` | direct | — | Requires a connected audio input |

<!-- catalog:matrix:end -->
