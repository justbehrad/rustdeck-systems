# Windows provider work

Read the root guide first. This crate owns native APIs and resource lifetimes.

1. Find the documented getter and setter for the same scope. Record units, supported versions, error contracts, availability and whether policy can block the change. If a safe getter or setter is missing, provide an honest link or read-only view.
2. Model the identifier, target and domain in Rust. Keep raw and display values distinct. For audio use stable endpoint IDs, including when names collide. Never redirect a disconnected output.
3. Contain unsafe code. Document pointer lifetime, ownership and parameter placement. Balance COM initialization, release allocations and unregister callbacks before disposing their owners. Keep callbacks short.
4. Add the catalog row, both locales, CLI parsing, controls, profile handling, review and undo. Confirm the new setting is reachable. A catalog entry alone does not provide direct control.
5. Exercise invalid values, no-op, conflict, unavailable target, partial outcome and selective undo with a test provider. Make release fallback explicit if hardware is absent.

On a Windows interactive test desktop use the filtered read command in [QA](../../docs/qa.md#version-040). Skip live_write_and_restore, live_screen and live_panel on personal hardware. Inspect any new ignored test first. Never run real writes against someone’s daily account. A temporary LOCALAPPDATA directory isolates app storage only. For a live write use a disposable VM and authorized test plan with a verified baseline, restoration and conflict case.

Network tests must avoid unintended outbound requests. Treat addresses, hardware identifiers and saved connections as sensitive. Keep traffic sampling scoped to the visible meter. Test counter rollover, switching adapters, pause and cleanup.
