# RustDeck Systems

[![Windows x64](https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml/badge.svg)](https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml)
[Downloads](https://github.com/justbehrad/rustdeck-systems/releases) · [RustyFiles add-on](docs/addon.md) · [Coverage](docs/coverage.md) · [QA](docs/qa.md) · [Contribute](CONTRIBUTING.md)

**Windows 11 x64 · Rust engine · Native WPF interface · English and Persian**

RustDeck lets you compare proposed settings with live Windows values, apply selected changes together and review what can still be restored. Save a setup as a profile, switch between a desk and a laptop configuration, or check a connection without leaving the app.

Created by **[Behrad Ghasemi (@justbehrad)](https://github.com/justbehrad)**. Project credits include **ParsaESC** and **Danyal**. See [contributors](https://github.com/justbehrad/rustdeck-systems/graphs/contributors) and [next work](NEXT.md).

![Three changes under review in Devices](docs/screenshots/mouse-review.png)

## Choose a download

[Open the latest release](https://github.com/justbehrad/rustdeck-systems/releases/latest). These experimental builds are unsigned. Compare the downloaded file with the SHA-256 in `SHA256SUMS.txt`.

| Package | Use it for | Updates |
|---|---|---|
| `*-setup-x64.exe` | Install for your account, with a Start menu entry and optional desktop shortcut | Open Preferences → About. Download and installation require a separate action. |
| `*-portable-x64.zip` | Extract all files, then run `rustdeck.exe` or `rustdeck.com` | Download the next release and extract it into a fresh folder. |
| `rustdeck-*-x64.zip` | RustyFiles add-on with its own desktop window | RustyFiles manages add-on versions. |
| `RustDeck-Theme-*.zip` | Matching appearance for RustyFiles | Separate host theme. |

## Try a change

1. Open **Home → All controls** and choose **Available**. Press **Ctrl+K** to find **Pointer speed**. Adjust it and compare the old and new values in **Review**. Choose **Discard** to try the workflow without changing Windows.
2. Open **Profiles → Capture** to save settings. Pick **My defaults** to put one profile on Home for review. Compare any two saved profiles and filter differences. Power rules can suggest a profile while RustDeck is running. Nothing applies automatically.
3. **Apply** checks current values again, writes selected changes and reads the results back. A group can partially succeed. **History** offers selective undo when the original target and verified value still match.
4. Choose the opening page in **Preferences → Startup**. The optional installer shortcut uses **Ctrl+Alt+D**. **Win+I** continues to open Windows Settings.

Switch languages under Preferences. [Persian quick start](docs/fa-IR.md) · [Full catalog in Persian](docs/features-fa.md) · [Agent guide](AGENTS.md)

![Two example profiles, compared without changing Windows](docs/screenshots/compare.png)

## What you can change in 0.3.0

**181 direct controls** are registered across ten areas. The [390-entry catalog](docs/coverage.md) also contains 179 Windows links, 7 information groups, 4 manual paths and 19 navigation entries. Hardware, policy, OS build and existing user preferences determine which controls are available. The filter shows the count for the current machine.

| Area | Controls | Examples |
|---|---:|---|
| System | 50 | Active power plan, sleep, CPU policy, lid and button actions, window snapping |
| Devices | 39 | Precision touchpad, Bluetooth, pointer and wheel behavior, keyboard repeat, AutoPlay |
| Accessibility | 29 | Sticky, Toggle, Filter and Mouse Keys, notifications and focus borders |
| Personalization | 24 | Light and dark modes, transparency, Start, taskbar and animation |
| Time and language | 16 | Regional formats, typing preferences and touch keyboard |
| Apps | 10 | File Explorer extensions, hidden items, thumbnails and selection |
| Display | 6 | ClearType, font smoothing and power plan brightness policy |
| Audio | 3 | Selected output volume and mute, default microphone mute |
| Gaming | 2 | Game Mode and Game Bar controller access |
| Network | 2 | Wi-Fi radio and automatic LAN proxy detection |

Radio changes can interrupt connectivity. Only a single unambiguous supported radio is eligible. Microphone controls use endpoint state without recording. Proxy discovery can change network routing. Supported account preferences use fixed existing Windows values. Settings that cannot be read safely stay unavailable. Some shell changes require reopening a window.

### Monitor performance

**Home → Performance** samples CPU and physical memory once per second while visible. Pause the graph or leave the page to clear the 60-sample history. The first CPU reading establishes a baseline. No performance samples are uploaded.

### Network and appearance

**Network & internet** includes local adapter health, IP and DNS information, a transfer-time calculator and a traffic graph. Start monitoring to compare upload and download, switch units or time ranges, pause, reset or copy samples as CSV. Usage alerts are advisory and count only monitored traffic. Calculate IPv4 or IPv6 subnets offline. Windows still handles DNS, manual proxy servers and VPN configuration.

![Offline IPv4 subnet calculation](docs/screenshots/subnet.png)

The optional DNS test resolves www.microsoft.com through Windows. The HTTPS test requests Microsoft headers. The download test retrieves a 5 MB sample from speed.cloudflare.com. These services can see requests and source addresses. Data charges may apply.

**Preferences → Window material** includes Solid, Mica, Acrylic and Liquid glass. Automatic uses the host appearance when available and otherwise requests Mica. Liquid glass processes desktop imagery locally on the GPU and can exclude the window from screen recordings. Availability depends on Windows, graphics support and accessibility preferences.

### Update checks and privacy

Checks are off by default. **Check now** contacts GitHub. If enabled, automatic checks run shortly after startup and daily while open. GitHub sees your source address. The installed app validates release metadata, download size and SHA-256 before handing the installer to Windows. These checks cannot protect against a compromised publisher account. No background service or startup task is installed. RustyFiles builds disable this updater.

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

Use Windows 11 x64, PowerShell 7, Python 3 for fixtures and catalog checks, NSIS 3 for setup, .NET Framework 4.8 with its built-in x64 C# compiler and WPF, rustup and x64 MinGW GNU windres on PATH. Use the stable GNU toolchain below. The build script compiles the view DLL, embeds the manifest and icon and copies the fonts.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --force-non-host --profile minimal --component rustfmt,clippy
rustup override set stable-x86_64-pc-windows-gnu
python scripts/catalog-docs.py --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
./tests/acceptance/UpdaterTests.ps1
./tests/acceptance/capture.ps1
./packaging/package.ps1 -SkipBuild
./packaging/test-addon.ps1
./target/release/rustdeck.exe
```

See [engineering decisions](docs/decisions.md) and [the add-on guide](docs/addon.md) for the architecture, separate RustyFiles theme and isolated store testing. Tagged builds publish the installer, three ZIPs and checksums from GitHub Actions. A release does not confer store approval.

## License

[MIT](LICENSE) for original project code. [Third-party notices](NOTICE.md) cover the vendored renderer, fonts and other dependencies. RustDeck Systems is an independent working name. No trademark clearance or endorsement by RustyFiles, Microsoft or the Rust Foundation is claimed.
