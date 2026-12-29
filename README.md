# RustDeck Systems

[![Windows x64](https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml/badge.svg)](https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml)
[Downloads](https://github.com/justbehrad/rustdeck-systems/releases) · [RustyFiles add-on](docs/addon.md) · [Coverage](docs/coverage.md) · [QA](docs/qa.md) · [Contribute](CONTRIBUTING.md)

Review Windows settings in English or Persian. Compare a draft with live values, apply selected changes and check which ones can still be undone. An experimental, unsigned Windows 11 x64 desktop app with a Rust engine, a native WPF view and a command line.

![Three changes under review in Devices](docs/screenshots/mouse-review.png)

## Start here

1. Download the **portable-x64** ZIP from Releases. Compare its SHA-256 with the published SHA256SUMS.txt. Extract the entire archive and open **rustdeck.exe** as a standard user.
2. Open **Home → All controls** for the direct settings or press **Ctrl+K** and search for a setting. Try **Pointer speed**. Adjust it, open **Review changes** and compare the values. **Discard** cancels the draft. **Apply** changes Windows.
3. Save a profile, pin a control or review a previous run under **History**. A later external change can make a restore unsafe. Check the current value before proceeding.

Switch languages in **Preferences**. The layout mirrors for right-to-left input. [Persian quick start](docs/fa-IR.md) · [Full catalog in Persian](docs/features-fa.md) · [Contributor agent guide](AGENTS.md)

![Persian light mode](docs/screenshots/home-fa-light.png)

### New in 0.2.0

- **Profiles → Compare** appears once you have two saved profiles. Choose a pair, swap sides or turn on **Differences only**. Comparing leaves your draft and Windows settings unchanged. Portable audio slots from different exports stay separate because their numbers cannot identify the same device.
- **Home → Performance** shows CPU usage, physical memory and uptime. It samples locally while the page is open and keeps up to 60 recent samples in memory. CPU usage needs two readings.
- **Network & internet → Subnet** calculates IPv4 and IPv6 ranges offline. Try `192.0.2.42/27` and choose **Calculate** to see the network `192.0.2.32/27` and 30 host addresses. Try `2001:db8::1/64` for IPv6. Copy a single result or the entire calculation.
- **Preferences → About** shows the version, licenses, project links and credits for **Behrad Ghasemi**, **ParsaESC** and **Danyal**.

### What you can change

| Area | Direct controls | Examples |
|---|---:|---|
| Devices | 25 | Pointer speed, precision and trails, button swap, double-click and drag distance, ClickLock, wheel behavior and keyboard repeat |
| Audio | 2 | Volume and mute for a selected output |
| Accessibility | 29 | Sticky, Toggle, Filter and Mouse keys with their shortcuts and sounds, touch feedback, caret width, focus borders, animation preference, message duration |
| Personalization | 15 | Window animation, icon labels, menu alignment, hover highlights and classic title bars |
| System | 15 | Screen and sleep timeouts, window arrangement, snap resizing, hover activation, taskbar flash count and screen saver wait |
| Display | 4 | Font smoothing, ClearType, its contrast and subpixel order |

Release 0.2.0 has 52 of these controls. The other 38 are in the current source and will ship with the next release. The [route matrix](docs/coverage.md) lists all 299 catalog entries, including read-only details, manual paths and links to Windows Settings. Some destinations depend on hardware or Windows edition. Windows controls default app selection. Individual snap behaviors depend on window arrangement being enabled.

![All controls with the category selector](docs/screenshots/all-controls.png)

### Network and appearance

**Network & internet** includes local adapter health, IP and DNS information, a transfer-time calculator and a traffic graph. Start monitoring to compare upload and download, switch units or time ranges, pause, reset or copy samples as CSV. Usage alerts are advisory and count only monitored traffic. Windows handles changes to connections, DNS and proxy settings.

![Connection checks and network navigation](docs/screenshots/connection-tests.png)

The optional DNS test resolves www.microsoft.com through Windows. The HTTPS test requests Microsoft headers. The download test retrieves a 5 MB sample from speed.cloudflare.com. These services can see requests and source addresses. Data charges may apply.

**Preferences → Window material** includes Solid, Mica, Acrylic and Liquid glass. Automatic uses the host appearance when available and otherwise requests Mica. Liquid glass processes desktop imagery locally on the GPU and can exclude the window from screen recordings. Availability depends on Windows, graphics support and accessibility preferences.

### Console

Use PowerShell from the extracted portable folder. The console and GUI share validation, storage and write checks.

```powershell
.\rustdeck.com controls --json
.\rustdeck.com resources --json
.\rustdeck.com search 'mouse speed' --json
.\rustdeck.com search 'mouse' --fa
.\rustdeck.com get mouse.speed
.\rustdeck.com set mouse.speed 7 --dry-run
.\rustdeck.com history --json
.\rustdeck.com --help
```

`resources` takes two local readings about 400 ms apart and returns one snapshot with CPU percentage, total and available physical memory in bytes, and uptime in seconds. Write commands require an explicit `--apply`. Review the dry run first. Some audio changes also require interactive confirmation.

### Data and removal

Local data lives under `%LOCALAPPDATA%\ControlSurface\v1`. Back up this directory with RustDeck closed. History is needed for undo. To remove the portable build, close the app and delete its extracted folder. Removing the program leaves settings, history, exports and intentional Windows changes in place. Review undo before clearing history. Use Preferences for deliberate local data removal.

## Build from source

Use Windows 11 x64, PowerShell 7, .NET Framework 4.8 with its built-in x64 C# compiler and WPF, rustup and x64 MinGW GNU windres on PATH. Local checks used Rust 1.100.1 and windres 2.36.1. The build script compiles the view DLL, embeds the manifest and icon and copies the fonts.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --force-non-host --profile minimal --component rustfmt,clippy
rustup override set stable-x86_64-pc-windows-gnu
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
./packaging/package.ps1 -SkipBuild
./packaging/test-addon.ps1
./target/release/rustdeck.exe
```

See [engineering decisions](docs/decisions.md) and [the add-on guide](docs/addon.md) for the architecture, separate RustyFiles theme and isolated store testing. Tagged builds publish the three ZIPs and checksums from GitHub Actions. A release does not confer store approval.

## License

[MIT](LICENSE) for original project code. [Third-party notices](NOTICE.md) cover the vendored renderer, fonts and other dependencies. RustDeck Systems is an independent working name. No trademark clearance or endorsement by RustyFiles, Microsoft or the Rust Foundation is claimed.
