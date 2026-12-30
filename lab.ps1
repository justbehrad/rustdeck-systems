cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_reads 2>&1|Select-String ': 2:|readable|panicked'
