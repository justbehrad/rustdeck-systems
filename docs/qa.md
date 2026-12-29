# Verification log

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
cargo test -p deck-windows --locked --offline -- --include-ignored
cargo build --workspace --release --locked --offline
./tests/acceptance/capture.ps1
./packaging/package.ps1 -Toolchain i2p-gnu -SkipBuild
./packaging/test-addon.ps1
```

`i2p-gnu` is a local toolchain alias. For a fresh install use the GNU toolchain and packaging defaults in the [README](../README.md).

## After version 0.2.0

The 38 additions were cross-compiled for x86_64-pc-windows-gnu with Rust 1.100.1 on Linux and exercised under Wine 9.0 with a disposable prefix. No Windows computer was used. Formatting passed. Clippy passed for the workspace apart from `missing_const_for_thread_local` in `glass.rs`, which the unchanged source also reports in this setup. The desktop crate was only type-checked, with stand-ins for `csc.exe` and `windres`, so the WPF view, layouts and screenshots still need a Windows run.

Under Wine, 11 additions changed, read back and returned to their original value: pointer precision, button swap, ClickLock time, both double-click and both drag distances, background images, ClearType, subpixel order and screen saver wait. A CLI run also applied pointer precision, recorded it and undid it. Wine does not implement Sticky, Toggle, Filter and Mouse keys, wheel routing or touch feedback, and ignores the audio description switch. Its power functions are stubs. Those additions are covered by unit tests of their flags and arguments only.

Before a release, run `live_reads` and then `live_write_and_restore` on a disposable Windows account. The second test writes every setting except audio and power timeouts and restores each one. It does nothing unless `RUSTDECK_DISPOSABLE_ACCOUNT` is `yes`.

```powershell
$env:RUSTDECK_DISPOSABLE_ACCOUNT = 'yes'
cargo test -p deck-windows --locked -- --ignored --nocapture live_
```

Check in particular wheel routing and ClickLock time, whose setter arguments the Microsoft reference describes differently, drag and double-click distances above 100% scaling, a fresh profile without a screen saver, persistence of the keyboard features after signing out, and power timeouts with a plan switch before undo.

## Screenshots and repeated checks

Run `./tests/acceptance/capture.ps1` from the project root after a release build. Python is used for a disposable database fixture. The harness launches the real Rust executable with an instrumented build of the same view sources and records the client area using RenderTargetBitmap. It deliberately omits native chrome. The history conflict is a seeded test run. The acceptance hook is absent from both shipped binaries.

[Home](screenshots/home.png) · [All controls](screenshots/all-controls.png) · [Transfer calculator](screenshots/calculator.png) · [Review](screenshots/mouse-review.png) · [Persian search](screenshots/search-fa.png) · [Profiles](screenshots/profiles.png) · [Conflict](screenshots/history-conflict.png) · [Narrow review](screenshots/width-360.png) · [Light](screenshots/light.png) · [Persian light](screenshots/home-fa-light.png) · [Network tests](screenshots/connection-tests.png)

## Performance observations

One initial visible run with interaction reached 107.2 MiB of private working set and averaged 0.90% of total machine CPU over one minute. It cannot establish the idle budget. In a separate off-screen instrumented run, the process used 34.4 MiB private working set at 30 seconds and accrued no measurable CPU time over the next 60 seconds. Off-screen rendering can suspend work. No inference about visible GPU work follows from this sample. The test hardware differs from the proposed baseline. Power state was not recorded. First-input latency, 30-run warm p95, five cold boots and a 500-entry input-to-render benchmark remain open.
