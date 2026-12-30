# RustDeck Systems · Next work

Start from [main](https://github.com/justbehrad/rustdeck-systems/tree/main) after the 0.4.0 merge. Read [AGENTS.md](AGENTS.md), the nearest crate guide, [QA](docs/qa.md) and [coverage](docs/coverage.md). Check [open issues](https://github.com/justbehrad/rustdeck-systems/issues) and pull requests before choosing a task. Use a separate topic branch per row. Record the Windows build, hardware class, exact checks and remaining gaps in the PR.

```powershell
git fetch origin
git switch -c feature/your-topic origin/main
rustup override set stable-x86_64-pc-windows-gnu
python scripts/catalog-docs.py --check
cargo test --workspace --locked
```

## P0 · Prove recovery and upgrades

| Work | Start in | Acceptance |
|---|---|---|
| Exercise changes on physical hardware | crates/windows/src/lib.rs, crates/application/src/tests.rs | Use a disposable account or VM. Capture the old value and owner, change one setting, verify, undo and compare the raw reading. Repeat with an external edit and with a changed power plan. Report unsupported values separately from passes. |
| Test sensitive controls with a second input path | crates/windows/src/radio.rs, microphone.rs, proxy.rs, touchpad.rs | On an isolated test device check permission refusal, multiple radios, device removal during consent, microphone replacement and LAN changes. Check both confirmation directions. No automatic reconnect or retry. Never test disconnection through a remote session. |
| Verify installer upgrades and the opt-in updater | packaging/installer/setup.nsi, crates/desktop/view/Updater.cs, Update.cs | Use a Windows 11 VM. Exercise a clean install, upgrade, locked files, denied attachment, cancellation, bad digest and uninstall. Verify shortcuts, retained data and that no update request occurs in the add-on. Keep official tags immutable. |
| Follow the RustyFiles review | [Listing reviews](https://github.com/gelenmedya/rustyfiles/pulls?q=is%3Apr+RustDeck), docs/addon.md | Check the current review before doing anything. Use the isolated store for install, repeated open, live appearance, update and removal. Record the exact ZIP hash and remaining issues. Only a maintainer can approve the listing. |

## P1 · Improve responsiveness and accessibility

- **Large lists** · Start at crates/desktop/src/state.rs and view/Render.cs. Measure cold start, 30 warm starts, input latency, memory and visible idle CPU/GPU with 500 rows. Reduce work on unrelated refreshes and keep Apply preflight fresh. Verify keyboard focus and unfinished edits survive refresh.
- **Device-backed screens** · Test the English and Persian layouts at 100%, 150% and 200%, high contrast, Narrator and reduced motion. Check 360 and 1280 widths, disconnected devices, keyboard-only review and mixed-direction names. Extend tests/acceptance/Capture.cs using disposable fixtures.
- **Defaults and profiles** · Exercise two simultaneous windows, a profile renamed externally and a deleted then recreated profile. Consider stable profile IDs with a reversible storage migration. The default must never silently select an unrelated profile or apply on startup.

## P2 · Expand with documented interfaces

- **Networking** · Explore per-adapter DNS configuration with documented Windows APIs. Preserve DHCP, IPv4/IPv6, adapter identity and encrypted DNS. Require explicit review, permission handling, re-read and rollback tests before enabling writes. Until then keep the Windows link.
- **Proxy editor** · Add validated address and bypass-list types to the domain, review, recovery and profiles. Keep secrets out of exports. Current toggles reuse saved values.
- **Displays** · Add per-monitor brightness only with a stable monitor identity, explicit capability checks, timeouts and hot-unplug tests. The physical control currently targets a compatible primary display. Keep power plan policy separate.
- **Audio** · Extend volume and mute to selected inputs and individual applications. Preserve the existing default input checks. Never infer identity from a display name or copy device IDs into portable exports.
- **Release integrity** · Evaluate code signing, reproducible builds and independent verification of release provenance. SHA-256 from the same GitHub release is an integrity check, not an independent publisher signature.

## Before opening a PR

Run the root checks, the relevant isolated tests and the commands in [packaging/AGENTS.md](packaging/AGENTS.md) for a packaging change. Regenerate catalog tables with `python scripts/catalog-docs.py` after adding settings. Update both locales, the CLI, profiles and restore tests. Keep the main README in English. Never add personal screenshots, device IDs, logs, tokens or local manifests. Do not tag, publish or contact maintainers without authorization.
