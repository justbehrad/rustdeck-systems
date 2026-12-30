<p align="center">
  <img src="assets/brand/brand.svg" width="82" height="82" alt="">
</p>

<h1 align="center">RustDeck Systems</h1>

<p align="center"><strong>Review Windows changes before you apply them.</strong><br>
Compare profiles, diagnose connections and restore individual settings from one native desktop app.</p>

<p align="center">
  <a href="https://github.com/justbehrad/rustdeck-systems/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/justbehrad/rustdeck-systems?style=flat-square&amp;color=ed773b&amp;label=download"></a>
  <a href="https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml"><img alt="Windows build and tests" src="https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-47634d?style=flat-square"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#first-change">First change</a> ·
  <a href="#network-tools">Network tools</a> ·
  <a href="#command-line">CLI</a> ·
  <a href="docs/fa-IR.md">Persian guide</a> ·
  <a href="#contribute">Contribute</a>
</p>

![A Windows desktop showing pointer controls and a review of pending changes](docs/screenshots/mouse-review.png)

**Windows 11 x64** · **English and Persian** · **Rust engine and native WPF** · **[267 direct controls across 476 searchable entries](docs/coverage.md)**

RustDeck reads the current value of each supported setting. Put a few changes in a draft, compare them side by side, and choose which ones to apply. If you later change your mind, History checks which values are still safe to restore.

[What changed in 0.4.0](docs/releases/v0.4.0.md) · [Control reference](docs/controls-v04.md) · [Network reference](docs/network-v04.md) · [Test evidence and limitations](docs/qa.md)

## Install

Choose one way to run RustDeck. The theme is a separate download for RustyFiles.

| Windows x64 download | How to use it |
| --- | --- |
| **[Installer](https://github.com/justbehrad/rustdeck-systems/releases/download/v0.4.0/RustDeck-Systems-0.4.0-setup-x64.exe)** | Install for your account. The optional desktop shortcut enables **Ctrl+Alt+D**. |
| **[Portable app and CLI](https://github.com/justbehrad/rustdeck-systems/releases/download/v0.4.0/RustDeck-Systems-0.4.0-portable-x64.zip)** | Extract the entire folder. Run `rustdeck.exe` for the desktop or `rustdeck.com` for the console. |
| **[RustyFiles add-on](https://github.com/justbehrad/rustdeck-systems/releases/download/v0.4.0/rustdeck-0.4.0-x64.zip)** | A separate window that follows the host appearance. RustyFiles manages add-on updates. [Host setup and store testing](docs/addon.md). |
| [RustyFiles theme](https://github.com/justbehrad/rustdeck-systems/releases/download/v0.4.0/RustDeck-Theme-0.4.0.zip) | Apply the matching palette in RustyFiles. The theme contains no executable. |

> [!IMPORTANT]
> These builds are experimental and unsigned. Compare the SHA-256 of your download with [the published checksums](https://github.com/justbehrad/rustdeck-systems/releases/download/v0.4.0/SHA256SUMS.txt). This detects a mismatched file. It cannot independently verify publisher identity. A GitHub release and a RustyFiles store listing are separate approvals.

<details>
<summary>Check a download with PowerShell</summary>

Open PowerShell in your download directory and run the command below. Substitute the exact filename if you chose a different package.

```powershell
Get-FileHash -Algorithm SHA256 .\RustDeck-Systems-0.4.0-setup-x64.exe
```

Compare all 64 hexadecimal characters with the line for that filename. Avoid running a package with a mismatched hash.

</details>

## First change

1. Press **Ctrl+K**, search for **Pointer speed** and adjust the slider. Your Windows value stays unchanged while you edit.
2. Open **Review** to see the current and proposed values. Choose **Discard** to try the workflow without changing Windows.
3. When you choose **Apply**, RustDeck reads the settings again and verifies each change. A group can partially succeed. Check the result for each item.
4. Open **History** to preview a selective undo. A later external edit or a replaced device can block restoration.

For a reusable setup, open **Profiles** and capture your settings. Compare two profiles, then choose one for **My defaults** on Home. Opening that shortcut creates a preview. Startup and power events never apply a profile automatically.

| Profile comparison | Recovery after an external edit |
| --- | --- |
| [![Two example profiles](docs/screenshots/compare.png)](docs/screenshots/compare.png) | [![A synthetic history conflict](docs/screenshots/history-conflict.png)](docs/screenshots/history-conflict.png) |

*The screenshots illustrate the workflow using earlier builds. The conflict is a test fixture.*

## What you can control

| Area | Examples |
| --- | --- |
| Desktop and files | Taskbar alignment and grouping, Start recommendations, wallpaper fit, slideshow timing, file extensions and single-click behavior |
| Power and display | Active plan, battery thresholds, sleep, cooling policy and physical brightness on a compatible primary display |
| Input and accessibility | Pointer speed, touchpad feedback, pen feedback, key timing, caret blink, visual alerts and contrast shortcuts |
| Sound | Volume and mute for a selected output or the default microphone. Inspect connected inputs, levels and call defaults without recording audio. |
| Language and formats | Supported calendars, 12/24-hour time, numeric separators, digit grouping, currency and list formatting |
| Connectivity | Wi-Fi, Bluetooth, LAN proxy discovery and switches for a previously saved proxy server or configuration script |

**Home → All controls → Available** shows the subset your hardware, Windows build, account and policies support. **Diagnostics → Needs attention** explains unavailable readings. The [coverage matrix](docs/coverage.md) distinguishes direct settings from information, Windows links, manual steps and internal navigation.

Changing a radio can disconnect your network, keyboard or mouse. Changing a proxy can redirect traffic. Read the confirmation and keep another way to control your device. **Win+I** continues to open Windows Settings.

## Network tools

Start with **Network & internet → Health**. Review the selected adapter, compare a saved in-memory reading, and preview a report built from fixed labels and numeric findings. Local health checks do not prove internet access.

| Task | Where to go |
| --- | --- |
| Explain a connection | **Overview** and **Adapters** show link speed, gateways, IP families, interface metrics, DHCP and DNS configuration where available. |
| Watch usage | **Traffic** shows upload and download rates, peaks, averages, session totals and budget estimates. Pause, reset or preview a CSV. Only measured intervals count. |
| Plan a transfer | **Calculator** estimates time, size or required throughput with overhead and a monthly allowance. |
| Work with CIDR | **Subnet** splits, compares and summarizes IPv4 and IPv6 networks offline. Try `192.0.2.42/27` or `2001:db8::1/64`. |
| Check a slow connection | **Tests** separates name resolution, secure connection stages, repeated TCP latency and a download sample. Review the destination and cost before starting. |

DNS server editing, proxy address editing, display mode changes and per-app audio mixing remain in Windows. See the [network test methodology](docs/network-v04.md) and [hardware requirements](docs/controls-v04.md).

## Appearance and performance

Choose **Automatic**, **Solid**, **Mica**, **Acrylic** or **Liquid Glass** in Preferences. Glass uses the local desktop image and can exclude the window from screen recordings. Effects depend on Windows, graphics support and accessibility preferences. A solid surface remains available.

**Home → Performance** samples CPU and physical memory once per second while open. The first CPU sample establishes a baseline. The graph holds at most 60 samples and clears when you leave.

[Light theme](docs/screenshots/light.png) · [Persian interface](docs/screenshots/home-fa-light.png) · [Narrow review](docs/screenshots/width-360.png) · [Persian catalog](docs/features-fa.md)

## Command line

Run these examples from an extracted portable package. They inspect settings or preview a change.

```powershell
.\rustdeck.com search "mouse speed" --json
.\rustdeck.com controls --json
.\rustdeck.com inputs --json
.\rustdeck.com resources --json
.\rustdeck.com get mouse.speed
.\rustdeck.com set mouse.speed 7 --dry-run --json
.\rustdeck.com --help
```

The CLI and desktop use the same Rust engine. A write requires explicit `--apply`. Sensitive changes require additional confirmation. Output can include private device information. Redact it before sharing.

## Privacy and removal

- **Local data.** Profiles, preferences and history live in `%LOCALAPPDATA%\ControlSurface\v1`. Close every window before backing up this directory. Clearing history can remove your ability to undo.
- **Network requests.** Optional tests use Windows DNS, HTTPS and TCP connections to `www.microsoft.com`, or a 5 MB download from `speed.cloudflare.com` plus transfer overhead. The resolver, proxy and destination can observe requests. Data charges may apply.
- **Updates.** Standalone checks contact GitHub. Automatic checks start disabled and run only while the app is open. Installation requires a separate action. The RustyFiles build disables this updater.
- **Uninstall.** Review History first. Uninstalling or deleting the extracted folder leaves intentional Windows changes, exports and local data in place. Preferences includes local data removal.

## Contribute

Start with [the roadmap](NEXT.md), [open issues](https://github.com/justbehrad/rustdeck-systems/issues) and [active pull requests](https://github.com/justbehrad/rustdeck-systems/pulls). Pick a focused task and check file ownership with other contributors.

| Guide | Purpose |
| --- | --- |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Report a bug or submit a change with reproducible evidence |
| [AGENTS.md](AGENTS.md) | Find the right crate, ownership rules and verification commands |
| [Engineering decisions](docs/decisions.md) | Follow the Rust engine, WPF bridge, storage and recovery design |
| [Verification log](docs/qa.md) | Reproduce checks and identify hardware gaps |

<a id="build-from-source"></a>
<details>
<summary><strong>Build from source on Windows 11 x64</strong></summary>

Use PowerShell 7, Python 3, Rustup, x64 MinGW GNU windres, and .NET Framework 4.8 with its built-in x64 C# compiler and WPF. Packaging the installer also requires NSIS 3.

```powershell
git clone https://github.com/justbehrad/rustdeck-systems.git
Set-Location rustdeck-systems
rustup toolchain install stable-x86_64-pc-windows-gnu --force-non-host --profile minimal --component rustfmt,clippy
rustup override set stable-x86_64-pc-windows-gnu
python.exe scripts/catalog-docs.py --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
.\target\release\rustdeck.exe
```

Use [the QA guide](docs/qa.md) for UI and network fixtures and [packaging instructions](packaging/AGENTS.md) for distribution. Real write tests require a disposable Windows environment.

</details>

## People and license

Created by **[Behrad Ghasemi](https://github.com/justbehrad)**. Project credits include **ParsaESC** and **Danyal**. Thanks to **[Roallic](https://github.com/Roallic)** for the expanded Windows controls and network tools, and to [everyone who contributes](https://github.com/justbehrad/rustdeck-systems/graphs/contributors).

[MIT license](LICENSE) · [Third-party notices](NOTICE.md) · [RustyFiles renderer attribution](vendor/rf-glass/UPSTREAM.md)

RustDeck Systems is an independent project. The working name has not been cleared as a trademark. No endorsement by Microsoft, RustyFiles or the Rust Foundation is implied.
