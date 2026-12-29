# Engineering decisions

## Process and user interface

The GUI entry point is a Windows subsystem Rust executable. It hosts a WPF view DLL through the local .NET Framework runtime. The presentation layer is C#. The command line runs without the view. GPUI 0.2.2 source inspection did not establish the Windows UI Automation behavior required for this app. WPF was selected for native controls, input, bidirectional layout and automation peers. The cost is a managed runtime, a second language and additional memory. A comparative GPUI prototype and a complete Narrator pass remain open.

The app keeps the system window frame and uses its own content, icon, palette and typography. The [workspace reference](workspace.svg) and [brand reference](../assets/brand/brand.svg) are design sources. The [screenshots](screenshots) come from the running app. [Tokens](../assets/tokens.json) and the [pinned RustyFiles design](https://github.com/gelenmedya/rustyfiles/tree/114d3662dd76cd768027c03a94c6eaa40d3edea2) informed the spacing, grouped controls and material treatment.

The window sends structured commands to an MTA worker. Sequence numbers suppress stale search responses. Settings and audio notifications are coalesced. The traffic page samples interface counters while active. Frozen brushes and bounded transitions avoid a continuous animation loop. The optional rf-glass renderer is separately licensed and uses a local DirectComposition target. Its appearance and fallback contract are in [the host guide](addon.md).

## Changes and recovery

Rust domain types constrain settings, targets, drafts and profiles. The Windows adapter uses SystemParametersInfo, Core Audio, power, shell, regional, WinINet, radio and fixed current-user preference interfaces for writes and reads back the result. GUI and CLI use the application engine, which checks current values and device identity, serializes writes and records individual outcomes. A multi-setting run can partially succeed. Undo reviews eligible items against live values. An interrupted write is never silently replayed.

Windows SQLite backs per-user state. The independent ControlSurface storage name lets profiles survive a display-name change. Keep the entire data directory together when backing up. The catalog is built from checked-in rows and parallel Persian and English resources. Only known routes are handed to Windows.

## Distribution

The portable package includes a console launcher. The RustyFiles ZIP has the same GUI, DLL and runtime assets with rustdeck.exe at its root. The theme is a separate host palette. GitHub Actions uses the locked source tree for each tag and only its release job can upload assets. The opt-in GitHub update check runs inside the standalone app. RustyFiles owns add-on updates. No resident service or startup task is installed.
