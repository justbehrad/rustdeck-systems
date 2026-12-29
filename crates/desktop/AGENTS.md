# Desktop work

Read the root guide. The Rust executable starts the CLR in runtime.rs. The release build compiles view/*.cs with the .NET Framework x64 csc in build.rs. Use C# syntax supported by that compiler. No browser runtime is required.

## Trace one action

Follow the action string from pages.rs or a feature module to the matching control in view. Window.cs queues work, Bridge.cs serializes the request, main.rs enters Rust and state.rs dispatches to the engine. Render.cs consumes the response. The search sequence is independent. Check stale results and focus when replacing content.

Keep IDs stable and translate labels separately. Use the existing row and action shapes and map each new action to a handler. Keep expensive reads and storage off the UI thread. Avoid repaint timers. Stop watchers, media counters and GPU activity with the owning page or window. A background refresh must preserve an unfinished edit.

## Visual checks

Compare a running build to docs/workspace.svg and the captures in docs/screenshots. Use the token palette and the actual host appearance. Preserve keyboard focus, accessible labels, logical RTL order, editable numbers and device names. Check both themes, both reading directions and widths 360, 480, 655, 656, 1179, 1180 and 1280. Exercise review, search, conflicts and cancellation. Check high contrast, reduced motion, scale and Narrator where available.

Use `./tests/acceptance/capture.ps1` from the root after a release build, with Python available for its disposable fixture. The extra capture hook belongs only in the acceptance assembly. Never ship it. Check captures for personal data before sharing. Explicitly label any history fixture.
