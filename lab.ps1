# Runs the opt-in checks of this module. They print facts and leave nothing changed.
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_screen live_display_text live_reads 2>&1 | Select-String -NotMatch 'Compiling|Finished|Running|^\s*$' | ForEach-Object { $_.Line }
