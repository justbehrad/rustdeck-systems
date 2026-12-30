# Agent guide for RustDeck Systems

Read this before editing. Pick a follow-up from [NEXT.md](NEXT.md) and check the current pull requests. The same guidance applies to a human contributor or a coding agent working from a fork. Keep the main [README](README.md) in English. See [Contributing](CONTRIBUTING.md) for reporting and collaboration. A closer AGENTS.md covers Windows adapters, the desktop UI and distribution.

## Find the right layer

| Change | Start here | Keep in sync |
|---|---|---|
| New setting or value type | crates/domain/src/settings and crates/domain/src/lib.rs | Windows provider, CLI, GUI, profiles, undo |
| Hardware or notifications | crates/windows/src | [Adapter rules](crates/windows/AGENTS.md), live read tests |
| Change review and recovery | crates/application/src | draft merge, preflight, history and undo scenarios |
| SQLite and profile files | crates/storage/src | schema, interrupted runs, portable import limits |
| Profile comparison | crates/desktop/src/edit/compare.rs | crates/desktop/view/Compare.cs, profile selection and audio identity |
| Network tools | [Network guide](docs/network-v04.md), crates/desktop/src/internet | tests/network, both languages, offline handling and report privacy |
| Windows controls | [Control guide](docs/controls-v04.md), crates/windows/src | tests/direct, test provider and disposable hardware checks |
| Subnet calculator | crates/desktop/src/internet/subnet.rs | crates/desktop/view/Subnet.cs, search terms in internet.rs |
| CPU and memory | crates/windows/src/resources.rs | desktop resources bridge in main.rs, Performance view, CLI resources command |
| Search or route | crates/catalog | assets/locales/en-US and fa-IR, docs/coverage.md |
| GUI action | crates/desktop/src/state.rs and pages.rs | [Desktop bridge](crates/desktop/AGENTS.md), tests/acceptance |
| Themes, host look | crates/ui/src/look.rs and assets/tokens.json | WPF Material.cs, vendor/rf-glass/UPSTREAM.md |
| Terminal interface | crates/cli/src/lib.rs | rustdeck.com examples, structured output and exit codes |
| Release or RustyFiles | packaging | [Release rules](packaging/AGENTS.md), docs/addon.md and the workflow |

Read [decisions](docs/decisions.md) for the architecture and [QA](docs/qa.md) for known gaps. Check existing issues and changes in your checkout before starting. Keep unrelated work intact. For parallel work, agree on ownership of files and message formats first. One integrator should run the workspace build after changes meet.

## Non-negotiable behavior

- Keep reads, reviews and writes distinct. Default to a draft. Only an explicit Apply or confirmed CLI write may mutate Windows. Automation proposes a change for review.
- Use documented Windows interfaces. Classify each entry as direct, information, system link or manual path. Show a useful reason for missing hardware or a blocked operation. Never manufacture a successful result.
- Validate at the domain boundary. Re-read before writing. Verify each result. A changed device, later external edit or ambiguous result must survive undo. Never retry interrupted writes automatically.
- Treat device names, network data, paths, local databases, screenshots and clipboard data as private. Test with disposable data. Keep external calls explicit and destination-specific. Never add telemetry or upload a user report by default.
- Keep profile comparison read-only. Match settings by ID and target. Portable audio slot numbers belong to a single export. Test swapped profiles, missing settings and renamed or removed selections.
- Keep subnet calculations offline. Test IPv4 /31 and /32, IPv6 /0 and /128, Persian digits and invalid input after a valid result. Use documentation addresses such as `192.0.2.42/27` and `2001:db8::1/64`.
- Limit Performance history to 60 in-memory samples while the page is open. Check that leaving stops sampling and returning establishes a fresh CPU baseline. Keep missing CPU readings distinct from zero usage.
- Preserve English and Persian, keyboard access, high contrast, reduced effects, the opaque fallback and narrow layouts. Use the existing token roles. Keep the default UI quiet at idle.
- Keep generated archives, local configuration and test captures out of commits. Never commit credentials. Redact examples. Do not tag, publish, message maintainers or make external changes from a contributor task without explicit authorization.

## Verify the change

Use the Windows GNU toolchain described in the README. From the repository root run

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Add a regression test that fails for the original problem. Prefer focused tests while iterating. Never loosen a check to get green CI. For a UI change run the acceptance harness in an isolated test session. Read the script before running it. For packaging, use the checks in packaging/AGENTS.md. Report the exact commands, test environment, passed and skipped checks, and any unverified behavior. Keep claims in docs/coverage.md traceable to a test or a recorded observation.
