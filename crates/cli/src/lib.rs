//! Command line entry point. Mutations share the GUI's writer lock and read-back.
#![forbid(unsafe_code)]

use application::Engine;
use clap::{Args, Parser, Subcommand};
use deck_windows::{Input, Output, WindowsProvider};
use domain::{DraftChange, Profile, Setting, SettingsProvider};
use serde_json::{Value, json};
use std::io::{self, IsTerminal, Write};

#[derive(Parser, Debug)]
#[command(
    name = "rustdeck",
    version,
    about = "Review Windows settings locally. Changes require --apply."
)]
struct Options {
    #[command(subcommand)]
    cmd: Command,
    /// Write one structured JSON value to stdout.
    #[arg(long, global = true)]
    json: bool,
    /// Show Persian catalog names and paths.
    #[arg(long, global = true)]
    fa: bool,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Sample CPU utilization, physical memory and system uptime locally.
    Resources,
    /// List directly editable settings and input types without reading this computer.
    Controls,
    /// Search local English and Persian settings. Never reads hardware.
    Search { query: String },
    /// Read a live value by ID.
    Get {
        id: String,
        /// Exact endpoint ID from outputs. Defaults to the current multimedia output.
        #[arg(long)]
        output: Option<String>,
    },
    /// List connected audio outputs and their exact endpoint IDs.
    Outputs,
    /// List connected microphones with their level, mute state and defaults. Never records.
    Inputs,
    /// Review one change. Enter true/false for a switch or page for full-page scrolling.
    Set {
        id: String,
        value: String,
        /// Exact endpoint ID from outputs. Defaults to the current multimedia output.
        #[arg(long)]
        output: Option<String>,
        #[command(flatten)]
        mode: Mode,
    },
    /// List profiles and review a saved profile or a built-in template.
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    /// List local runs, newest first.
    History,
    /// Review restoring verified changes that are still safe to undo.
    Undo {
        run_id: String,
        #[command(flatten)]
        mode: Mode,
    },
    /// Ask Windows to open a catalog route, for example devices/mouse.
    Open { route: String },
}

#[derive(Args, Debug)]
struct Mode {
    /// Only read and review (the default).
    #[arg(long, conflicts_with = "apply")]
    dry_run: bool,
    /// Write after a fresh conflict check. Audio risks require interactive confirmation.
    #[arg(long)]
    apply: bool,
}
#[derive(Subcommand, Debug)]
enum ProfileCommand {
    List,
    Apply {
        name: String,
        /// Map a portable output for this run, e.g. --map "output:1=DEVICE_ID".
        #[arg(long = "map", value_name = "REFERENCE=ID")]
        mappings: Vec<String>,
        #[command(flatten)]
        mode: Mode,
    },
}

type Result<T> = std::result::Result<T, String>;

fn control_catalog(fa: bool) -> Vec<Value> {
    catalog::entries().iter().filter(|e|e.kind=="direct").map(|e|{
        let input=if e.id=="mouse.lines" {
            json!({"type":"integer_or_page","min":0,"max":u32::MAX-1})
        }else if let Some(labels)=domain::choices(e.id){
            json!({"type":"choice","options":labels.iter().map(|(en,persian)|if fa{persian}else{en}).collect::<Vec<_>>()})
        }else if let Some((min,max))=domain::numeric_bounds(e.id){
            json!({"type":"integer","min":min,"max":max})
        }else{json!({"type":"boolean"})};
        json!({"id":e.id,"title":e.title(fa),"category":e.category,"input":input,"target":if e.id.starts_with("audio."){"output"}else{"user"}})
    }).collect()
}

fn setting_value(id: &str, text: &str) -> Result<Value> {
    let value = match (id, text) {
        ("mouse.lines", "page") => json!({"mode":"page"}),
        ("mouse.lines", num) => {
            json!({"mode":"lines","count":num.parse::<u32>().map_err(|_|"2: Enter a nonnegative line count or page.")?})
        }
        // A choice accepts its name in either language or its position.
        _ if let Some(position) = domain::choices(id).and_then(|labels| {
            labels.iter().position(|(en, fa)| {
                en.eq_ignore_ascii_case(text) || domain::normalize(fa) == domain::normalize(text)
            })
        }) =>
        {
            json!(position)
        }
        (_, "true" | "on") => json!(true),
        (_, "false" | "off") => json!(false),
        (_, num) => json!(
            num.parse::<u32>()
                .map_err(|_| "2: Enter a whole number or true/false.")?
        ),
    };
    domain::validate(id, &value)?;
    Ok(value)
}

fn list_inputs(inputs: &[Input]) -> Value {
    Value::Array(
        inputs
            .iter()
            .map(|i| {
                json!({"id":i.device.id,"name":i.device.name,"default":i.device.default,
                    "calls":i.calls,"volume":i.volume,"mute":i.mute})
            })
            .collect(),
    )
}
fn list_outputs(outputs: &[Output]) -> Value {
    Value::Array(
        outputs
            .iter()
            .map(|o| json!({"id":o.id,"name":o.name,"default":o.default}))
            .collect(),
    )
}
fn target(id: &str, requested: Option<&str>, outputs: &[Output]) -> Result<String> {
    if !id.starts_with("audio.") {
        if requested.is_some() {
            return Err("2: --output only applies to audio.".into());
        }
        return Ok("user".into());
    }
    outputs
        .iter()
        .find(|o| requested.map_or(o.default, |s| s == o.id))
        .map(|o| o.id.clone())
        .ok_or_else(|| "3: Output unavailable. Use outputs to list connected endpoints.".into())
}

fn resolve(settings: &mut [Setting], outputs: &[Output], mappings: &[String]) -> Result<bool> {
    let mut ids = std::collections::BTreeMap::new();
    for spec in mappings {
        let Some((reference, id)) = spec.split_once('=') else {
            return Err("2: Supply a mapping such as output:1=DEVICE_ID.".into());
        };
        if !domain::is_portable(reference)
            || !settings.iter().any(|s| s.target == reference)
            || ids.insert(reference, id).is_some()
        {
            return Err("2: Duplicate or unknown output reference.".into());
        }
    }
    let mut mapped = false;
    let mut used = std::collections::BTreeMap::new();
    for s in settings.iter_mut().filter(|s| s.id.starts_with("audio.")) {
        let reference = s.target.as_str();
        let wanted = if domain::is_portable(reference) {
            mapped = true;
            if reference != "output:1" && !ids.contains_key(reference) {
                return Err(format!("4: Map {reference} with --map before applying."));
            }
            ids.get(reference).copied()
        } else {
            Some(reference)
        };
        let output = target(&s.id, wanted, outputs)?;
        if let Some(other) = used.insert(output.clone(), reference.to_owned())
            && other != reference
        {
            return Err("4: Each profile output must map to a distinct device.".into());
        }
        s.target = output;
    }
    Ok(mapped)
}

/// Returns changes and, for a profile, the settings this computer cannot read.
fn drafts(
    provider: &mut dyn SettingsProvider,
    settings: Vec<Setting>,
) -> Result<(Vec<DraftChange>, Vec<String>)> {
    if settings.is_empty() {
        return Err("2: Empty profiles cannot be applied.".into());
    }
    let single = settings.len() == 1;
    let mut changes = Vec::new();
    let mut skipped = Vec::new();
    for Setting { id, target, value } in settings {
        domain::validate(&id, &value)?;
        let before = match provider.read(&id, &target) {
            Ok(before) => before,
            Err(e) if !single && !id.starts_with("audio.") => {
                skipped.push(format!("{id}: {e}"));
                continue;
            }
            Err(e) => return Err(e),
        };
        before.check(&id, &target)?;
        let change = DraftChange { before, value };
        if !change.is_noop() {
            changes.push(change)
        }
    }
    changes.sort_by(|a, b| domain::order(a).cmp(&domain::order(b)));
    Ok((changes, skipped))
}

struct Review<'a> {
    changes: Vec<DraftChange>,
    skipped: Vec<String>,
    profile: Option<&'a str>,
    undo: Option<&'a str>,
    mapping: bool,
}
impl Review<'_> {
    fn new(changes: Vec<DraftChange>) -> Self {
        Self {
            changes,
            skipped: Vec::new(),
            profile: None,
            undo: None,
            mapping: false,
        }
    }
    fn preview(&self, retention: usize, outputs: &[Output]) -> Value {
        let rows:Vec<_>=self.changes.iter().map(|c|{
            let device=outputs.iter().find(|o|o.id==c.before.target).map(|o|&o.name);
            json!({"id":c.before.id,"target":c.before.target,"device":device,"current":c.before.value,
                "requested":domain::display_value(&c.before.id,&c.value),
                "audioWarning":domain::needs_confirmation(c)&&domain::caution(c).is_none(),
                "caution":domain::caution(c).map(caution_text)})
        }).collect();
        json!({"profile":self.profile,"undoOf":self.undo,"changes":rows,
            "skipped":self.skipped,"historyLimit":retention,"confirmOutput":self.mapping,
            "requiresConfirmation":self.mapping||retention==0||self.changes.iter().any(domain::needs_confirmation)})
    }
}
fn caution_text(reason: domain::Caution) -> &'static str {
    match reason {
        domain::Caution::Input => {
            "Typing, clicking or pointing will respond differently. Filter keys ignores short key presses."
        }
        domain::Caution::Connection => "Wireless devices or the network can disconnect.",
        domain::Caution::Microphone => "Unmuting can expose sound to apps with microphone access.",
        domain::Caution::Proxy => {
            "Changes which proxy Windows uses. It may cut access or send traffic through another server."
        }
        domain::Caution::Protection => "This makes your account less protected.",
    }
}
fn confirm(prompt: &str, preview: &Value) -> Result<()> {
    if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        return Err(format!(
            "4: Confirmation required in an interactive console. {prompt}"
        ));
    }
    let mut stderr = io::stderr().lock();
    writeln!(
        stderr,
        "{preview:#}\n{prompt}\nType YES to continue or press Enter to cancel."
    )
    .map_err(|e| e.to_string())?;
    stderr.flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    if answer.trim() == "YES" {
        Ok(())
    } else {
        Err("4: Cancelled. No changes written.".into())
    }
}

fn show(json_output: bool, data: Value) -> Result<()> {
    let mut stream = io::stdout().lock();
    if json_output {
        writeln!(stream, "{data}")
    } else {
        writeln!(stream, "{data:#}")
    }
    .map_err(|e| e.to_string())
}

fn execute(
    engine: &mut Engine,
    p: &mut WindowsProvider,
    review: Review<'_>,
    mode: Mode,
    as_json: bool,
) -> Result<i32> {
    let outputs = if review
        .changes
        .iter()
        .any(|c| c.before.id.starts_with("audio."))
    {
        p.outputs()?
    } else {
        Vec::new()
    };
    let retention = engine.retention()?;
    let preview = review.preview(retention, &outputs);
    if !mode.apply || review.changes.is_empty() {
        let conflict = review.changes.is_empty() && !review.skipped.is_empty();
        show(
            as_json,
            json!({"dryRun":!mode.apply,"applied":false,"review":preview}),
        )?;
        return Ok(if conflict { 4 } else { 0 });
    }
    let mut warnings = Vec::new();
    if review.mapping {
        warnings.push("Confirm the mapped output devices shown above.")
    }
    if retention == 0 {
        warnings.push("History is off. This command cannot be undone after exit.")
    }
    if review
        .changes
        .iter()
        .any(|c| domain::needs_confirmation(c) && domain::caution(c).is_none())
    {
        warnings.push("Volume will increase or an output will be unmuted.")
    }
    let reasons: std::collections::BTreeSet<_> =
        review.changes.iter().filter_map(domain::caution).collect();
    warnings.extend(reasons.into_iter().map(caution_text));
    if !warnings.is_empty() {
        confirm(&warnings.join("\n"), &preview)?
    }
    let run = engine.apply(
        p,
        &review.changes,
        "cli",
        review.profile,
        review.undo,
        !warnings.is_empty(),
    )?;
    let code = match run.status.as_str() {
        "verified" => 0,
        "partial" | "uncertain" => 5,
        _ => run
            .items
            .iter()
            .find_map(|i| i.error.as_deref())
            .map_or(1, error_code),
    };
    show(as_json, json!({"run":run,"skipped":review.skipped}))?;
    Ok(code)
}

fn error_code(err: &str) -> i32 {
    err.split_once(':')
        .and_then(|(c, _)| c.parse().ok())
        .filter(|c| matches!(c, 1..=5))
        .unwrap_or(1)
}

const TEMPLATES: [(&str, &str); 3] = [
    ("Presentation", "ارائه"),
    ("Silent study", "مطالعه بی‌صدا"),
    ("Daily work", "کار روزانه"),
];

fn template(name: &str, p: &mut WindowsProvider) -> Result<Profile> {
    let key = domain::normalize(name);
    let Some(index) = TEMPLATES
        .iter()
        .position(|(en, fa)| domain::normalize(en) == key || domain::normalize(fa) == key)
    else {
        return Err("2: Unknown profile.".into());
    };
    let entry = |id: &str, value: Value| Setting {
        id: id.into(),
        target: if id.starts_with("audio.") {
            "output:1"
        } else {
            "user"
        }
        .into(),
        value,
    };
    let settings = match index {
        0 => vec![
            entry("audio.volume", json!(32)),
            entry("mouse.speed", json!(7)),
            entry("mouse.lines", json!({"mode":"lines","count":2})),
        ],
        1 => vec![
            entry("audio.mute", json!(true)),
            entry("mouse.lines", json!({"mode":"lines","count":6})),
        ],
        _ => {
            let mut rows = Vec::new();
            let devices = p.outputs().unwrap_or_default();
            for e in catalog::entries().iter().filter(|e| e.kind == "direct") {
                if let Ok(t) = target(e.id, None, &devices)
                    && let Ok(v) = p.read(e.id, &t)
                {
                    rows.push(Setting {
                        id: e.id.into(),
                        target: t,
                        value: v.value,
                    })
                }
            }
            rows
        }
    };
    Ok(Profile {
        name: name.to_owned(),
        settings,
    })
}

fn dispatch(
    Options {
        cmd,
        json: as_json,
        fa,
    }: Options,
) -> Result<i32> {
    match cmd {
        Command::Resources => {
            let mut monitor = deck_windows::resources::Monitor::default();
            monitor.sample(true)?;
            std::thread::sleep(std::time::Duration::from_millis(400));
            show(as_json, monitor.sample(false)?)?;
        }
        Command::Controls => show(as_json, Value::Array(control_catalog(fa)))?,
        Command::Search { query } => {
            let hits = catalog::search(&query);
            if as_json {
                let found:Vec<_>=hits.into_iter().map(|h|{
                    let e=h.entry;
                    json!({"title":e.title(fa),"id":e.id,"route":e.route,"path":e.path(fa),"category":e.category,
                           "method":e.kind,"reason":h.reason(fa),"suggestion":h.value,"requirement":e.requirement(fa)})
                }).collect();
                show(true, Value::Array(found))?;
            } else {
                let mut stream = io::stdout().lock();
                if hits.is_empty() {
                    writeln!(
                        stream,
                        "{}",
                        if fa {
                            "موردی پیدا نشد"
                        } else {
                            "No matches."
                        }
                    )
                    .map_err(|e| e.to_string())?;
                }
                for h in hits {
                    let e = h.entry;
                    writeln!(
                        stream,
                        "{}\t{}\t{}\t{}\t{}\t{}{}",
                        e.id,
                        e.title(fa),
                        e.method(fa),
                        e.path(fa),
                        e.route,
                        e.requirement(fa),
                        h.value.map(|v| format!(" {v}%")).unwrap_or_default()
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
        }
        Command::Open { route } => {
            let entry = catalog::link_for_route(&route)
                .ok_or("2: Unknown Windows page. Use a route returned by search.")?;
            let suffix = entry.suffix.ok_or("2: Page has no Windows link.")?;
            deck_windows::launch(suffix)?;
            show(
                as_json,
                json!({"requestAccepted":true,"route":route,"manualPath":entry.path(fa)}),
            )?;
        }
        Command::Outputs => show(as_json, list_outputs(&WindowsProvider::new()?.outputs()?))?,
        Command::Inputs => show(as_json, list_inputs(&WindowsProvider::new()?.inputs()?))?,
        Command::Get { id, output } => {
            let entry = catalog::find(&id).ok_or("2: Unknown setting.")?;
            let mut p = WindowsProvider::new()?;
            if entry.kind == "info" && output.is_none() {
                let key = id.trim_start_matches("info.");
                let value = p.info_one(key, fa)?;
                show(as_json, json!({"id":id,"value":value}))?;
            } else if entry.kind == "direct" {
                let devices = if id.starts_with("audio.") {
                    p.outputs()?
                } else {
                    Vec::new()
                };
                let target = target(&id, output.as_deref(), &devices)?;
                let v = p.read(&id, &target)?;
                show(as_json, json!(v))?;
            } else {
                return Err("2: Select a readable setting.".into());
            }
        }
        Command::History => show(as_json, json!(Engine::open()?.history()?))?,
        Command::Profile {
            command: ProfileCommand::List,
        } => {
            let profiles = Engine::open()?.profiles()?;
            let mut names: Vec<_> = profiles
                .iter()
                .map(|p| json!({"name":p.name,"count":p.settings.len(),"template":false}))
                .collect();
            for (en, fa_name) in TEMPLATES {
                let name = if fa { fa_name } else { en };
                if !profiles
                    .iter()
                    .any(|p| domain::normalize(&p.name) == domain::normalize(name))
                {
                    names.push(json!({"name":name,"template":true}));
                }
            }
            show(as_json, Value::Array(names))?;
        }
        Command::Set {
            id,
            value,
            output,
            mode,
        } => {
            let value = setting_value(&id, &value)?;
            let mut p = WindowsProvider::new()?;
            let devices = if id.starts_with("audio.") {
                p.outputs()?
            } else {
                Vec::new()
            };
            let target = target(&id, output.as_deref(), &devices)?;
            let (plan, _) = drafts(&mut p, vec![Setting { id, target, value }])?;
            return execute(
                &mut Engine::open()?,
                &mut p,
                Review::new(plan),
                mode,
                as_json,
            );
        }
        Command::Profile {
            command:
                ProfileCommand::Apply {
                    name,
                    mappings,
                    mode,
                },
        } => {
            let mut p = WindowsProvider::new()?;
            let mut engine = Engine::open()?;
            let mut profile = match engine
                .profiles()?
                .into_iter()
                .find(|p| domain::normalize(&p.name) == domain::normalize(&name))
            {
                Some(saved) => saved,
                None => template(&name, &mut p)?,
            };
            let devices = if profile.settings.iter().any(|s| s.id.starts_with("audio.")) {
                p.outputs()?
            } else {
                Vec::new()
            };
            let mapped = resolve(&mut profile.settings, &devices, &mappings)?;
            let (changes, skipped) = drafts(&mut p, profile.settings)?;
            let mut review = Review::new(changes);
            review.skipped = skipped;
            review.profile = Some(&profile.name);
            review.mapping = mapped
                && review
                    .changes
                    .iter()
                    .any(|change| change.before.id.starts_with("audio."));
            return execute(&mut engine, &mut p, review, mode, as_json);
        }
        Command::Undo { run_id, mode } => {
            let mut p = WindowsProvider::new()?;
            let mut engine = Engine::open()?;
            let (changes, skipped) = engine.undo_plan(&mut p, &run_id)?;
            let mut review = Review::new(changes);
            review.undo = Some(&run_id);
            review.skipped = skipped;
            return execute(&mut engine, &mut p, review, mode, as_json);
        }
    }
    Ok(0)
}

pub fn run() -> i32 {
    let opts = match Options::try_parse() {
        Ok(opts) => opts,
        Err(e) => {
            let code = e.exit_code();
            let _ = e.print();
            return code;
        }
    };
    let as_json = opts.json;
    match dispatch(opts) {
        Ok(code) => code,
        Err(err) => {
            let code = error_code(&err);
            if as_json {
                let _ = show(true, json!({"code":code,"error":err}));
            } else {
                let _ = writeln!(io::stderr(), "{err}");
            }
            code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutating_verbs_are_safe_by_default() {
        for args in [
            vec!["rustdeck", "set", "mouse.speed", "12"],
            vec!["rustdeck", "profile", "apply", "Presentation"],
            vec!["rustdeck", "undo", "id"],
        ] {
            let opts = Options::try_parse_from(&args).unwrap();
            let mode = match opts.cmd {
                Command::Set { mode, .. }
                | Command::Profile {
                    command: ProfileCommand::Apply { mode, .. },
                }
                | Command::Undo { mode, .. } => mode,
                _ => panic!(),
            };
            assert!(!mode.apply);
            assert!(
                Options::try_parse_from(args.iter().copied().chain(["--dry-run", "--apply"]))
                    .is_err()
            );
        }
    }
    struct OneUnreadable;
    impl SettingsProvider for OneUnreadable {
        fn read(&mut self, id: &str, target: &str) -> Result<domain::ObservedValue> {
            if id == "mouse.precision" || target != "user" {
                return Err("3: Custom value".into());
            }
            Ok(domain::ObservedValue {
                id: id.into(),
                target: target.into(),
                value: json!(5),
                raw: json!(5),
                time: 1,
            })
        }
        fn write(&mut self, _: &str, _: &str, _: &Value) -> Result<()> {
            unreachable!("drafts never write")
        }
    }
    #[test]
    fn one_unreadable_setting_does_not_block_a_profile() {
        let setting = |id: &str, target: &str, value| Setting {
            id: id.into(),
            target: target.into(),
            value,
        };
        let precision = setting("mouse.precision", "user", json!(true));
        let speed = setting("mouse.speed", "user", json!(7));
        let (changes, skipped) =
            drafts(&mut OneUnreadable, vec![precision.clone(), speed.clone()]).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].before.id, "mouse.speed");
        assert_eq!(skipped, ["mouse.precision: 3: Custom value"]);
        // A direct request and a missing audio device remain errors.
        assert!(drafts(&mut OneUnreadable, vec![precision]).is_err());
        let mute = setting("audio.mute", "missing", json!(true));
        assert!(drafts(&mut OneUnreadable, vec![mute, speed]).is_err());
    }
    #[test]
    fn advertised_controls_use_valid_inputs_in_both_languages() {
        // The rules and the catalog must name the same settings.
        let mut rules: Vec<_> = domain::settings::all().map(|spec| spec.id).collect();
        let mut listed: Vec<_> = catalog::entries()
            .iter()
            .filter(|e| e.kind == "direct")
            .map(|e| e.id)
            .collect();
        rules.sort_unstable();
        listed.sort_unstable();
        assert_eq!(rules, listed);
        let english = control_catalog(false);
        assert_eq!(english.len(), listed.len());
        for (row, translated) in english.iter().zip(control_catalog(true)) {
            let id = row["id"].as_str().unwrap();
            assert_eq!(row["id"], translated["id"]);
            assert_eq!(row["input"]["type"], translated["input"]["type"]);
            assert!(!translated["title"].as_str().unwrap().trim().is_empty());
            let input = &row["input"];
            if input["type"] == "boolean" {
                for value in ["true", "false"] {
                    assert!(setting_value(id, value).is_ok(), "{id}");
                }
            } else if input["type"] == "choice" {
                let names = input["options"].as_array().unwrap();
                let persian = translated["input"]["options"].as_array().unwrap();
                assert_eq!(names.len(), persian.len());
                for (i, (en, fa)) in names.iter().zip(persian).enumerate() {
                    for text in [en.as_str().unwrap(), fa.as_str().unwrap(), &i.to_string()] {
                        assert_eq!(setting_value(id, text), Ok(json!(i)), "{id} {text}");
                    }
                }
                assert!(setting_value(id, &names.len().to_string()).is_err());
            } else {
                for bound in ["min", "max"] {
                    assert!(setting_value(id, &input[bound].to_string()).is_ok(), "{id}");
                }
            }
        }
    }
    #[test]
    fn strict_input() {
        assert_eq!(
            setting_value("mouse.lines", "page").unwrap(),
            json!({"mode":"page"})
        );
        assert_eq!(
            setting_value("mouse.lines", "0").unwrap(),
            json!({"mode":"lines","count":0})
        );
        for (id, value) in [
            ("audio.volume", "0.1"),
            ("audio.volume", "101"),
            ("keyboard.delay", "4"),
            ("mouse.speed", "0"),
            ("unknown", "1"),
            ("mouse.lines", "4294967295"),
        ] {
            assert!(setting_value(id, value).is_err())
        }
        assert_eq!(error_code("4: Confirm"), 4);
        assert_eq!(error_code("Failed"), 1);
    }
    #[test]
    fn profile_outputs_never_switch_on_disconnect() {
        let outputs = [
            Output {
                id: "A".into(),
                name: "Same".into(),
                default: false,
            },
            Output {
                id: "B".into(),
                name: "Same".into(),
                default: true,
            },
        ];
        let mut settings = [Setting {
            id: "audio.volume".into(),
            target: "output:1".into(),
            value: json!(32),
        }];
        assert!(resolve(&mut settings, &outputs, &["output:1=A".into()]).unwrap());
        assert_eq!(settings[0].target, "A");
        assert!(resolve(&mut settings, &outputs[1..], &[]).is_err());
        assert_eq!(target("audio.volume", None, &outputs).unwrap(), "B");
        assert!(target("audio.volume", None, &[]).is_err());
    }
    #[test]
    fn reject_unregistered_routes() {
        for route in [
            "ms-settings:display",
            "devices/mouse?x",
            "windowsupdate-action",
            "../devices/mouse",
            "cmd.exe",
            "profile",
        ] {
            let cli = Options::try_parse_from(["rustdeck", "open", route]).unwrap();
            assert_eq!(error_code(&dispatch(cli).unwrap_err()), 2)
        }
    }
}
