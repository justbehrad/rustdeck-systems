# Verification log

## Version 0.4.0

Local release verification on Windows 11 Home x64 (26300.10251) used PowerShell 7, Rust 1.101.0 stable Windows GNU, cached crates and NSIS. The commands below passed. Use the toolchain in the [README](../README.md) and read the scripts before running them.

```powershell
python.exe scripts/catalog-docs.py --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p deck-windows --locked -- --ignored --skip live_write_and_restore --skip live_screen --skip live_panel --nocapture
cargo build --workspace --release --locked
./tests/acceptance/UpdaterTests.ps1
./tests/network/run.ps1
./tests/acceptance/capture.ps1
./tests/network/pages.ps1
./packaging/package.ps1 -SkipBuild
./packaging/test-addon.ps1
```

- **Rust** — 171 passed, 10 ignored by default. Seven additional live read tests passed. The interface comparison agreed on all 26 address-family metrics, including a disconnected interface with an absent metric. No live Windows write or panel test ran on the personal desktop.
- **Desktop** — The isolated harness checked navigation, microphone controls and input details, diagnostics filtering, profiles, history, performance and both languages. Network pages fit at 360 and 1280 px in English and Persian. The report check compared 88 private texts. Fixtures cover the common adapter name Wi-Fi. Always review a report before sharing.
- **Network and updates** — Meter, planner, loopback probe and updater fixtures passed. This run did not measure a public connection or install a live update.
- **Packaging** — Built the portable ZIP, add-on, theme and installer. Checked add-on and theme members and launch/exit via host, shortcut and uninstall modes. Local protocol tests leave the actual store upgrade path unverified.

Manual work remains for write and restore on real hardware, multiple monitors and microphones, display scaling, high contrast, Narrator and full installer upgrades. See [NEXT](../NEXT.md) for reproduction goals. Never run the entire ignored suite on a daily account.

## Earlier baseline

Windows 11 Home x64 10.0.26300.10251, 12 logical processors, 16 GB RAM. Local checks used Rust 1.100.1 Windows GNU and PowerShell 7 on 2026-12-29. See [the catalog matrix](coverage.md) for per-route scope. This is an unsigned experimental build.

| Phase | Evidence | Still to verify |
|---|---|---|
| Shell and layout | Acceptance run loaded the English and Persian home screens in dark and light, switched pages and captured narrow and wide review. | Narrator, keyboard-only full flow, forced high contrast, reduced motion, Snap, DPI transitions across displays and 200% zoom. |
| Direct changes | The portable console read pointer speed 10, proposed 7 in dry-run and read 10 again. The test provider exercises conflict handling and repeated undo. | A controlled live write and selective undo matrix in a disposable Windows account. |
| Catalog | Automated lookup in both languages and Windows read-only tests. | Live destination of each Settings link on different editions, policies and hardware. |
| Profiles and history | Profile save, template review, simulated volume 62 to 32 to 42, conflicts, storage corruption, concurrent writers, partial execution and recovery tests. | Real hot unplug during apply, power loss during persistence and application upgrade. |
| Automation and CLI | Power suggestion logic, dry-run parsing, portable CLI and route rejection tests. | Physical power source changes and parity of every CLI and GUI outcome. |
| Distribution | Local ZIP checks and isolated host arguments, direct launch and uninstall exit. | Upgrade from a previous store version and a clean Windows install. |

The initial [clean Windows CI](https://github.com/justbehrad/rustdeck-systems/actions/runs/52540459485) ran formatting, Clippy with warnings denied, locked tests, release packaging and the extracted console smoke test. The expanded version passed 44 workspace tests and all three opt-in Windows tests separately, with locked release build, formatting and Clippy clean. The portable ZIP extracted to a directory with spaces. Its console listed all 39 controls, read and dry-ran one proposal per control and left isolated history empty. The UI harness also exercised All controls, category filtering, menu delay review, discard, local network health and the calculator. An isolated run exercised traffic pause, resume, reset, unit changes and Persian decimal entry. Budget threshold crossing and CSV clipboard output remain untested. The optional renderer check uses an isolated pattern. Live desktop capture, actual external network probes and full GPU performance remain unverified.

## Version 0.2.0

The local Windows GNU run passed 52 workspace tests with three live tests skipped by default. Running the Windows suite with ignored tests enabled passed 16 tests including those three. The portable CLI in a new directory with spaces listed 52 controls, read and dry-ran one proposal for each, returned CPU and memory data and left history empty. The add-on harness compared member hashes and sizes and passed host, shortcut and uninstall launch checks. These are isolated protocol tests, not confirmation of upstream catalog acceptance.

The desktop harness verified both names on [About](screenshots/about.png), CPU and memory sampling, pause, the 60-point bound and clearing on navigation. It exercised [profile comparison with two QA profiles](screenshots/compare.png), swapping, filtering and [the offline subnet calculator](screenshots/subnet.png) with documentation addresses for IPv4 and IPv6. No Windows settings were applied. Live rollback and the manual tests in the table remain open.

Local commands with cached dependencies and the Windows GNU toolchain on PATH

```powershell
cargo +stable fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
./tests/acceptance/capture.ps1
./packaging/package.ps1 -Toolchain i2p-gnu -SkipBuild
./packaging/test-addon.ps1
```

`i2p-gnu` is a local toolchain alias. For a fresh install use the GNU toolchain and packaging defaults in the [README](../README.md).

## Version 0.3.0

This release extends the 90-control contribution with Explorer, power, account, regional, touchpad, microphone, proxy and radio adapters. The [coverage table](coverage.md) counts registered controls. A missing value, policy or unsupported device is a legitimate unavailable result. The application suite includes a regression for a verified value coming from the wrong power plan. The isolated desktop harness checks credits, default selection, rename and deletion, network controls, filtering, comparison and CPU history.

Repeat from the repository root on Windows 11 x64 with the stable GNU toolchain, PowerShell 7, Python 3 and NSIS 3.11. The updater harness uses local fixtures. The live read command explicitly excludes the write harness. A temporary application database does not isolate Windows preferences.

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
python scripts/catalog-docs.py --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p deck-windows --locked -- --ignored --skip live_write_and_restore --skip live_screen --skip live_panel --nocapture
cargo build --workspace --release --locked
./tests/acceptance/UpdaterTests.ps1
./tests/acceptance/capture.ps1
./packaging/package.ps1 -SkipBuild
./packaging/test-addon.ps1
```

The Windows workflow uses a fresh runner for the separate opt-in write test. It excludes microphone, proxy and radio changes and skips unsafe power samples. See the [tag workflow](https://github.com/justbehrad/rustdeck-systems/actions/workflows/windows.yml) for exact results and skips. The installer workflow can skip old Windows builds. A physical-device rollback matrix, real in-app upgrade, cross-monitor DPI, high contrast, Narrator and full performance measurements remain open in [NEXT.md](../NEXT.md).

## Screenshots and repeated checks

Run `./tests/acceptance/capture.ps1` from the project root after a release build. Python is used for a disposable database fixture. The harness launches the real Rust executable with an instrumented build of the same view sources and records the client area using RenderTargetBitmap. It deliberately omits native chrome. The history conflict is a seeded test run. The acceptance hook is absent from both shipped binaries.

[Home](screenshots/home.png) · [All controls](screenshots/all-controls.png) · [Transfer calculator](screenshots/calculator.png) · [Review](screenshots/mouse-review.png) · [Persian search](screenshots/search-fa.png) · [Profiles](screenshots/profiles.png) · [Conflict](screenshots/history-conflict.png) · [Narrow review](screenshots/width-360.png) · [Light](screenshots/light.png) · [Persian light](screenshots/home-fa-light.png) · [Network tests](screenshots/connection-tests.png)

## Performance observations

One initial visible run with interaction reached 107.2 MiB of private working set and averaged 0.90% of total machine CPU over one minute. It cannot establish the idle budget. In a separate off-screen instrumented run, the process used 34.4 MiB private working set at 30 seconds and accrued no measurable CPU time over the next 60 seconds. Off-screen rendering can suspend work. No inference about visible GPU work follows from this sample. The test hardware differs from the proposed baseline. Power state was not recorded. First-input latency, 30-run warm p95, five cold boots and a 500-entry input-to-render benchmark remain open.
