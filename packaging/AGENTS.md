# Distribution and host protocol

Read the root guide and [add-on guide](../docs/addon.md). From a locked release build use PowerShell 7 at the repository root.

```powershell
./packaging/package.ps1 -SkipBuild
./packaging/test-addon.ps1
```

Regenerate NOTICE.md with packaging/notices.ps1 after dependency or attribution changes. Inspect the licenses first. Verify both ZIP layouts, digest, member sizes, optional fonts, GUI launch, console output and clean shutdown. Use a fresh directory with spaces. Never include a development view DLL or local manifests in release assets.

The add-on has rustdeck.exe at the ZIP root. Keep the portable console launcher separate. The theme has a top-level theme.toml. Respect RUSTYFILES_LOOK, shortcut fallback, the versioned schema and malformed-file recovery. When testing the actual store, use the isolated host option. Never edit a user's installed.json or replace their host configuration.

Re-read the current upstream submission and theme guides before preparing a listing. Only submit an approved public version built by a tagged workflow. Independently download the exact attached ZIP and compare byte count and SHA-256. Check uploader, source license, logo, screenshots, network disclosure, data retention and changed permissions. Do not move a public tag. A catalog PR is separate from release approval.
