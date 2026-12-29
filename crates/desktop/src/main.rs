#![windows_subsystem = "windows"]
mod internet;
mod pages;
mod runtime;
mod state;
use serde_json::{Value, json};
use state::App;
use std::cell::RefCell;
thread_local! { static STATE:RefCell<Option<App>>=const{RefCell::new(None)}; }
thread_local! { static SAMPLES:RefCell<deck_windows::resources::Monitor>=RefCell::default(); }

fn handle(request: Value) -> Result<Value, String> {
    let action = request["a"].as_str().unwrap_or_default();
    let val = request["v"].as_str().unwrap_or_default();
    match action {
        "resources" => return SAMPLES.with_borrow_mut(|s| s.sample(request["reset"] == true)),
        "counters" => {
            let (rx, tx) = deck_windows::network::counters(val)?;
            return Ok(json!({"rx":rx,"tx":tx}));
        }
        "tokens" => {
            return Ok(
                json!({"tokens":serde_json::from_str::<Value>(ui::TOKENS).unwrap(),"theme":ui::look::theme(),"lang":ui::look::language(),"path":ui::look::path(),"version":env!("CARGO_PKG_VERSION"),"debug":cfg!(debug_assertions)}),
            );
        }
        "glass" => {
            let params = serde_json::from_value(request["params"].clone()).ok();
            let h = request["hwnd"].as_i64().unwrap_or_default() as isize;
            let running = deck_windows::glass(h, request["dark"] == true, params);
            return Ok(json!({"starting":deck_windows::glass_starting(h),"running":running}));
        }
        "stop" => {
            STATE.with(|s| s.take());
            return Ok(json!({}));
        }
        _ => {}
    }
    STATE.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = Some(App::new(&request)?);
        }
        let app = slot.as_mut().unwrap();
        app.dispatch(action, val, &request)
    })
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--uninstall") {
        return;
    }
    if !args.is_empty()
        && !args.iter().any(|a| {
            a == "--theme"
                || a == "--lang"
                || a.starts_with("--theme=")
                || a.starts_with("--lang=")
                || a == "--settings"
        })
    {
        // SAFETY: attach only to the caller's console. No new console is created.
        unsafe {
            windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
        }
        std::process::exit(deck_cli::run());
    }
    if let Err(e) = runtime::run() {
        runtime::failure(&e);
    }
}
mod edit;
mod history;
