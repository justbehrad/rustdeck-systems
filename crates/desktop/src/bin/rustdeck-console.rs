fn main() {
    if std::env::args_os().len() == 1 {
        let r = std::env::current_exe()
            .and_then(|exe| std::process::Command::new(exe.with_file_name("rustdeck.exe")).spawn());
        if let Err(e) = r {
            eprintln!("{e}");
            std::process::exit(1)
        }
    } else {
        std::process::exit(deck_cli::run())
    }
}
