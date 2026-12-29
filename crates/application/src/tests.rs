use super::*;
use serde_json::json;
use tempfile::{TempDir, tempdir};
#[derive(Default)]
struct TestProvider {
    data: BTreeMap<(String, String), ObservedValue>,
    fail: String,
    denied: String,
    vanish: String,
    writes: Vec<String>,
    after_write: Option<(&'static str, &'static str, Value)>,
}
impl TestProvider {
    fn set(&mut self, id: &str, target: &str, value: Value) {
        let raw = if id == "audio.volume" {
            json!(value.as_f64().unwrap() / 100.)
        } else {
            value.clone()
        };
        self.data.insert(
            (id.into(), target.into()),
            ObservedValue {
                id: id.into(),
                target: target.into(),
                value,
                raw,
                time: 1,
            },
        );
    }
    fn draft(&mut self, id: &str, target: &str, value: Value) -> DraftChange {
        DraftChange {
            before: self.read(id, target).unwrap(),
            value,
        }
    }
}
impl SettingsProvider for TestProvider {
    fn validate(&mut self, id: &str, _: &str, value: &Value) -> Result<(), String> {
        if self.denied == id {
            return Err("3: Managed by your organization.".into());
        }
        validate_write(id, value)
    }
    fn read(&mut self, id: &str, target: &str) -> Result<ObservedValue, String> {
        self.data
            .get(&(id.into(), target.into()))
            .cloned()
            .ok_or("3: Output disconnected.".into())
    }
    fn write(&mut self, id: &str, target: &str, value: &Value) -> Result<(), String> {
        self.writes.push(id.into());
        if self.fail == id {
            return Err("Denied".into());
        }
        if self.vanish == id {
            self.data.remove(&(id.into(), target.into()));
            return Ok(());
        }
        self.set(id, target, domain::display_value(id, value));
        if id == "audio.volume" && value.is_f64() {
            self.data.get_mut(&(id.into(), target.into())).unwrap().raw = value.clone()
        }
        if let Some((id, target, value)) = self.after_write.take() {
            self.set(id, target, value)
        }
        Ok(())
    }
}
fn setup() -> (Engine, TestProvider, TempDir) {
    let temp = tempdir().unwrap();
    let engine = Engine::open_at(temp.path()).unwrap();
    let mut p = TestProvider::default();
    p.set("mouse.speed", "user", json!(10));
    p.set("mouse.lines", "user", json!({"mode":"lines","count":3}));
    p.set("audio.volume", "A", json!(62));
    p.set("audio.volume", "B", json!(88));
    p.set("audio.mute", "A", json!(false));
    (engine, p, temp)
}
fn presentation(p: &mut TestProvider) -> [DraftChange; 3] {
    [
        p.draft("audio.volume", "A", json!(32)),
        p.draft("mouse.speed", "user", json!(7)),
        p.draft("mouse.lines", "user", json!({"mode":"lines","count":2})),
    ]
}
fn apply(e: &mut Engine, p: &mut TestProvider, v: &[DraftChange]) -> Run {
    e.apply(p, v, "test", Some("Presentation"), None, false)
        .unwrap()
}

#[test]
fn presentation_62_32_42_and_repeated_undo() {
    let (mut e, mut p, dir) = setup();
    let changes = presentation(&mut p);
    let run = apply(&mut e, &mut p, &changes);
    assert_eq!(run.status, "verified");
    assert_eq!(p.read("audio.volume", "A").unwrap().value, 32);
    assert_eq!(p.read("mouse.speed", "user").unwrap().value, 7);
    p.set("audio.volume", "A", json!(42));
    // Reopen the database. Undo must work with new observation timestamps.
    drop(e);
    let mut e = Engine::open_at(dir.path()).unwrap();
    let (undo, reasons) = e.undo_plan(&mut p, &run.id).unwrap();
    assert_eq!(undo.len(), 2);
    assert_eq!(reasons.len(), 1);
    assert!(reasons[0].contains("42%"));
    let undo_run = e
        .apply(&mut p, &undo, "undo", None, Some(&run.id), false)
        .unwrap();
    assert_eq!(undo_run.items.len(), 2);
    assert_eq!(undo_run.status, "verified");
    assert_eq!(p.read("audio.volume", "A").unwrap().value, 42);
    assert_eq!(p.read("mouse.speed", "user").unwrap().value, 10);
    assert_eq!(p.read("mouse.lines", "user").unwrap().value["count"], 3);
    assert!(e.undo_plan(&mut p, &run.id).unwrap().0.is_empty());
    assert!(
        e.apply(&mut p, &undo, "undo", None, Some(&run.id), false)
            .is_err()
    );
    assert_eq!(e.history().unwrap().len(), 2);
}

#[test]
fn preflight_refuses_missing_output_policy_or_conflict_without_partial_changes() {
    let (mut e, mut p, _dir) = setup();
    let changes = presentation(&mut p);
    p.denied = "mouse.speed".into();
    assert!(
        e.apply(&mut p, &changes, "cli", None, None, false)
            .unwrap_err()
            .starts_with("3:")
    );
    p.denied.clear();
    p.set("mouse.speed", "user", json!(12));
    assert!(
        e.apply(&mut p, &changes, "cli", None, None, false)
            .unwrap_err()
            .starts_with("4:")
    );
    p.set("mouse.speed", "user", json!(10));
    p.data.remove(&("audio.volume".into(), "A".into()));
    assert!(e.apply(&mut p, &changes, "cli", None, None, false).is_err());
    assert!(p.writes.is_empty());
    assert_eq!(p.read("audio.volume", "B").unwrap().value, 88);
    assert!(e.history().unwrap().is_empty());
}

#[test]
fn partial_stop_and_unknown_results_are_never_retried() {
    let (mut e, mut p, _dir) = setup();
    let changes = presentation(&mut p);
    p.fail = "mouse.lines".into();
    let run = apply(&mut e, &mut p, &changes);
    assert_eq!(run.status, "partial");
    assert_eq!(
        run.items
            .iter()
            .map(|x| x.status.as_str())
            .collect::<Vec<_>>(),
        ["verified", "failed", "skipped"]
    );
    assert_eq!(e.undo_plan(&mut p, &run.id).unwrap().0.len(), 1);
    p.vanish = "mouse.speed".into();
    let run = apply(&mut e, &mut p, &changes[1..2]);
    assert_eq!(run.status, "uncertain");
    assert_eq!(p.writes, ["audio.volume", "mouse.lines", "mouse.speed"]);
    assert!(e.undo_plan(&mut p, &run.id).unwrap().0.is_empty());
}

#[test]
fn raw_volume_conflicts_and_unmute_order() {
    let (mut e, mut p, _dir) = setup();
    let mut changes = vec![
        p.draft("audio.volume", "A", json!(32)),
        p.draft("audio.mute", "A", json!(true)),
    ];
    let run = apply(&mut e, &mut p, &changes);
    assert_eq!(p.writes, ["audio.mute", "audio.volume"]);
    p.data
        .get_mut(&("audio.volume".into(), "A".into()))
        .unwrap()
        .raw = json!(0.321);
    let (undo, reasons) = e.undo_plan(&mut p, &run.id).unwrap();
    assert_eq!(undo.len(), 1);
    assert_eq!(reasons.len(), 1);
    changes = vec![
        p.draft("audio.mute", "A", json!(false)),
        p.draft("audio.volume", "A", json!(50)),
    ];
    assert!(
        e.apply(&mut p, &changes, "test", None, None, false)
            .unwrap_err()
            .starts_with("4:")
    );
    e.apply(&mut p, &changes, "test", None, None, true).unwrap();
    assert_eq!(
        p.writes,
        ["audio.mute", "audio.volume", "audio.volume", "audio.mute"]
    );
}

#[test]
fn raw_volume_undo_survives_reload() {
    let (mut e, mut p, dir) = setup();
    let exact = json!(0.623_103_4_f32);
    p.data
        .get_mut(&("audio.volume".into(), "A".into()))
        .unwrap()
        .raw = exact.clone();
    let changes = presentation(&mut p);
    let run = apply(&mut e, &mut p, &changes[..1]);
    drop(e);
    let mut e = Engine::open_at(dir.path()).unwrap();
    let (undo, _) = e.undo_plan(&mut p, &run.id).unwrap();
    assert_eq!(undo[0].value, exact);
    e.apply(&mut p, &undo, "undo", None, Some(&run.id), true)
        .unwrap();
    assert_eq!(p.read("audio.volume", "A").unwrap().raw, exact);
}

#[test]
fn later_history_blocks_earlier_until_resolved() {
    let (mut e, mut p, _dir) = setup();
    let speed = p.draft("mouse.speed", "user", json!(7));
    let first = apply(&mut e, &mut p, &[speed]);
    let speed = p.draft("mouse.speed", "user", json!(12));
    let second = apply(&mut e, &mut p, &[speed]);
    p.set("mouse.speed", "user", json!(7));
    assert!(e.undo_plan(&mut p, &first.id).unwrap().0.is_empty());
    p.set("mouse.speed", "user", json!(12));
    let (undo, _) = e.undo_plan(&mut p, &second.id).unwrap();
    e.apply(&mut p, &undo, "undo", None, Some(&second.id), false)
        .unwrap();
    assert_eq!(e.undo_plan(&mut p, &first.id).unwrap().0.len(), 1);
    p.set("mouse.speed", "user", json!(12));
    assert!(e.undo_plan(&mut p, &first.id).unwrap().0.is_empty());
}

#[test]
fn independent_changes_between_writes_are_preserved() {
    let (mut e, mut p, _dir) = setup();
    let changes = presentation(&mut p);
    p.after_write = Some(("mouse.speed", "user", json!(12)));
    let run = apply(&mut e, &mut p, &changes);
    assert_eq!(run.status, "partial");
    assert_eq!(p.read("mouse.speed", "user").unwrap().value, 12);
    assert!(!p.writes.iter().any(|id| id == "mouse.speed"));
}
#[test]
fn no_history_is_session_only_and_cross_process_lock_is_enforced() {
    let (mut e, mut p, dir) = setup();
    let changes = presentation(&mut p);
    let guard = e.store.lock().unwrap();
    let mut other = Engine::open_at(dir.path()).unwrap();
    assert!(
        other
            .apply(&mut p, &changes, "cli", None, None, false)
            .unwrap_err()
            .starts_with("4:")
    );
    assert!(p.writes.is_empty());
    drop(guard);
    e.set_retention(0).unwrap();
    let run = apply(&mut e, &mut p, &changes);
    assert!(other.history().unwrap().is_empty());
    assert!(e.store.history().unwrap().is_empty());
    assert_eq!(e.undo_plan(&mut p, &run.id).unwrap().0.len(), 3);
    other.clear_history().unwrap();
    assert!(e.history().unwrap().is_empty());
}

#[test]
fn recovery_never_replays_an_interrupted_change() {
    let (mut e, mut p, dir) = setup();
    let changes = presentation(&mut p);
    let mut run = apply(&mut e, &mut p, &changes);
    run.status = "pending".into();
    run.items[2].status = "pending".into();
    run.items[2].verified = None;
    let guard = e.store.lock().unwrap();
    e.store.record(&guard, &run, 30).unwrap();
    drop(guard);
    drop(e);
    let mut e = Engine::open_at(dir.path()).unwrap();
    let recovered = e.recover(&mut p).unwrap();
    assert_eq!(recovered[0].status, "partial");
    assert_eq!(recovered[0].items[2].status, "uncertain");
    assert_eq!(e.undo_plan(&mut p, &run.id).unwrap().0.len(), 2);
    assert!(e.recover(&mut p).unwrap().is_empty());
    assert_eq!(p.writes.len(), 3);
}

#[test]
fn retention_preserves_recent_and_clear_does_not_change_devices() {
    let (mut e, mut p, _dir) = setup();
    assert_eq!(e.retention().unwrap(), 30);
    e.set_retention(10).unwrap();
    for n in 1..=12 {
        let change = p.draft("mouse.speed", "user", json!(n));
        apply(&mut e, &mut p, &[change]);
    }
    assert_eq!(e.history().unwrap().len(), 10);
    let writes = p.writes.len();
    e.clear_data().unwrap();
    assert_eq!(e.retention().unwrap(), 30);
    assert!(e.history().unwrap().is_empty());
    assert_eq!(p.writes.len(), writes);
}

#[test]
fn input_changes_need_confirmation_only_when_switched_on() {
    for id in ["accessibility.filterKeys", "mouse.swapButtons"] {
        let change = |from: bool, to: bool| DraftChange {
            before: ObservedValue {
                id: id.into(),
                target: "user".into(),
                value: json!(from),
                raw: json!(from),
                time: 1,
            },
            value: json!(to),
        };
        assert!(domain::needs_confirmation(&change(false, true)));
        assert!(!domain::needs_confirmation(&change(true, false)));
        assert!(!domain::needs_confirmation(&change(true, true)));
    }
}
