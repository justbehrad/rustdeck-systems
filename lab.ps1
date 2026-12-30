$global:ErrorActionPreference='Continue'
try{./tests/direct/panel.ps1 2>&1|Select-String -NotMatch 'Compiling|Finished|Running|Doc-tests|^\s*$'}catch{"FAILED: $_"}
"namespace left behind: $(@(Get-CimInstance -Namespace root -ClassName __Namespace -Filter "Name='RustDeckTest'").Count)"
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_screen live_display_text 2>&1|Select-String -NotMatch 'Compiling|Finished|Running|Doc-tests|^\s*$'
