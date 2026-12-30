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
    active_plan: Option<&'static str>,
}
impl TestProvider {
    fn set(&mut self, id: &str, target: &str, value: Value) {
        let raw = if id == "audio.volume" {
            json!(value.as_f64().unwrap() / 100.)
        } else if id == "microphone.volume" {
            json!({"scope":"input-a","value":value.as_f64().unwrap() / 100.})
        } else if id == "microphone.mute" {
            json!({"scope":"input-a","value":value})
        } else if id.starts_with("power.") {
            json!({"scope": self.active_plan.unwrap_or("balanced"), "value":value})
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
        if id == "microphone.volume" && value.is_f64() {
            self.data.get_mut(&(id.into(), target.into())).unwrap().raw["value"] = value.clone()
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
fn cautions_cover_both_network_transitions_and_only_risky_input_positions() {
    let mut warned = 0;
    for spec in domain::settings::all() {
        let Some((reason, when)) = spec.caution else {
            continue;
        };
        let change = |from: bool, to: bool| DraftChange {
            before: ObservedValue {
                id: spec.id.into(),
                target: "user".into(),
                value: json!(from),
                raw: json!(from),
                time: 1,
            },
            value: json!(to),
        };
        assert_eq!(domain::caution(&change(!when, when)), Some(reason));
        assert!(domain::needs_confirmation(&change(!when, when)));
        let both = matches!(reason, domain::Caution::Proxy | domain::Caution::Connection);
        assert_eq!(domain::needs_confirmation(&change(when, !when)), both);
        assert_eq!(
            domain::caution(&change(when, !when)),
            both.then_some(reason)
        );
        assert!(!domain::needs_confirmation(&change(when, when)));
        warned += 1;
    }
    assert!(warned > 1);
}

#[test]
fn undo_restores_a_scoped_value_and_respects_a_new_owner() {
    let reading = |plan: &str, seconds: u32| ObservedValue {
        id: "power.sleepPlugged".into(),
        target: "user".into(),
        value: json!(seconds),
        raw: json!({"scope":plan,"value":seconds}),
        time: 1,
    };
    /// Behaves like the power module. The active plan owns the value.
    struct Plans {
        active: &'static str,
        seconds: std::collections::BTreeMap<&'static str, u32>,
    }
    impl SettingsProvider for Plans {
        fn read(&mut self, id: &str, target: &str) -> Result<ObservedValue, String> {
            let seconds = self.seconds[self.active];
            Ok(ObservedValue {
                id: id.into(),
                target: target.into(),
                value: json!(seconds),
                raw: json!({"scope":self.active,"value":seconds}),
                time: 1,
            })
        }
        fn write(&mut self, _: &str, _: &str, value: &Value) -> Result<(), String> {
            let seconds = value.as_u64().ok_or("2: Expected seconds")? as u32;
            self.seconds.insert(self.active, seconds);
            Ok(())
        }
    }
    let folder = tempfile::tempdir().unwrap();
    let mut engine = Engine::open_at(folder.path()).unwrap();
    let mut plans = Plans {
        active: "balanced",
        seconds: [("balanced", 900), ("saver", 60)].into(),
    };
    let change = DraftChange {
        before: reading("balanced", 900),
        value: json!(60),
    };
    let run = engine
        .apply(&mut plans, &[change], "test", None, None, false)
        .unwrap();
    assert_eq!(run.status, "verified");
    // The other plan happens to have the same timeout. Leave it alone.
    plans.active = "saver";
    let (changes, skipped) = engine.undo_plan(&mut plans, &run.id).unwrap();
    assert!(changes.is_empty() && skipped.len() == 1, "{skipped:?}");
    assert!(skipped[0].contains("settings context changed"));
    plans.active = "balanced";
    let (changes, _) = engine.undo_plan(&mut plans, &run.id).unwrap();
    assert_eq!(changes[0].value, json!(900));
    let undo = engine
        .apply(&mut plans, &changes, "test", None, Some(&run.id), false)
        .unwrap();
    assert_eq!(undo.status, "verified");
    assert_eq!(plans.seconds, [("balanced", 900), ("saver", 60)].into());
}

#[test]
fn same_requested_number_from_a_different_plan_is_not_proof_of_a_write() {
    let (mut e, mut p, _dir) = setup();
    p.set("power.sleepPlugged", "user", json!(600));
    let change = p.draft("power.sleepPlugged", "user", json!(1200));
    // The test double publishes a matching value under another owner after write.
    p.active_plan = Some("other-plan");
    let run = apply(&mut e, &mut p, &[change]);
    assert_eq!(run.items[0].status, "uncertain");
    assert!(e.undo_plan(&mut p, &run.id).unwrap().0.is_empty());
}

#[test]
fn undo_rejects_mismatched_history_owners_even_when_live_reading_matches() {
    let (mut e, mut p, dir) = setup();
    p.set("power.sleepPlugged", "user", json!(600));
    let changes = [
        p.draft("power.sleepPlugged", "user", json!(1200)),
        p.draft("mouse.speed", "user", json!(7)),
    ];
    let mut run = apply(&mut e, &mut p, &changes);
    let (original_undo, _) = e.undo_plan(&mut p, &run.id).unwrap();
    assert_eq!(original_undo.len(), 2);
    // Simulate an older journal that marked a readback from a different owner
    // as verified. The current plan matches the readback, not the baseline.
    let power = run
        .items
        .iter_mut()
        .find(|i| i.before.id == "power.sleepPlugged")
        .unwrap();
    power.before.raw["scope"] = json!("other-plan");
    let guard = e.store.lock().unwrap();
    e.store.record(&guard, &run, 30).unwrap();
    drop(guard);
    drop(e);
    let mut e = Engine::open_at(dir.path()).unwrap();
    let (undo, skipped) = e.undo_plan(&mut p, &run.id).unwrap();
    assert_eq!(undo.len(), 1);
    assert_eq!(undo[0].before.id, "mouse.speed");
    assert_eq!(skipped.len(), 1);
    assert!(
        e.apply(&mut p, &original_undo, "undo", None, Some(&run.id), false)
            .is_err()
    );
    e.apply(&mut p, &undo, "undo", None, Some(&run.id), false)
        .unwrap();
    assert_eq!(p.read("power.sleepPlugged", "user").unwrap().value, 1200);
    assert_eq!(p.read("mouse.speed", "user").unwrap().value, 10);
}

#[test]
fn microphone_gain_is_verified_before_unmuting_and_exactly_restored_after_mute() {
    let (mut e, mut p, dir) = setup();
    p.set("microphone.mute", "user", json!(true));
    p.set("microphone.volume", "user", json!(82));
    let key = ("microphone.volume".into(), "user".into());
    let exact = json!(0.819_256_f32);
    p.data.get_mut(&key).unwrap().raw["value"] = exact.clone();
    let changes = [
        p.draft("microphone.mute", "user", json!(false)),
        p.draft("microphone.volume", "user", json!(20)),
    ];
    let run = e.apply(&mut p, &changes, "test", None, None, true).unwrap();
    assert_eq!(run.status, "verified");
    assert_eq!(p.writes, ["microphone.volume", "microphone.mute"]);
    drop(e);
    let mut e = Engine::open_at(dir.path()).unwrap();
    let (undo, _) = e.undo_plan(&mut p, &run.id).unwrap();
    let restored = e
        .apply(&mut p, &undo, "undo", None, Some(&run.id), false)
        .unwrap();
    assert_eq!(restored.status, "verified");
    assert_eq!(p.writes[2..], ["microphone.mute", "microphone.volume"]);
    assert_eq!(p.data[&key].raw["value"], exact);
}

#[test]
fn a_failed_gain_change_never_enables_the_microphone() {
    let (mut e, mut p, _dir) = setup();
    p.set("microphone.mute", "user", json!(true));
    p.set("microphone.volume", "user", json!(90));
    p.fail = "microphone.volume".into();
    let changes = [
        p.draft("microphone.mute", "user", json!(false)),
        p.draft("microphone.volume", "user", json!(20)),
    ];
    let run = e.apply(&mut p, &changes, "test", None, None, true).unwrap();
    assert_eq!(run.status, "failed");
    assert_eq!(p.writes, ["microphone.volume"]);
    assert_eq!(p.read("microphone.mute", "user").unwrap().value, true);
}

#[test]
fn microphone_unmute_requires_an_unchanged_level_on_the_same_input() {
    let (mut e, mut p, _dir) = setup();
    p.set("microphone.mute", "user", json!(true));
    p.set("microphone.volume", "user", json!(12));
    let changes = [
        p.draft("mouse.speed", "user", json!(7)),
        p.draft("microphone.mute", "user", json!(false)),
    ];
    let key = ("microphone.volume".into(), "user".into());
    p.data.get_mut(&key).unwrap().raw["scope"] = json!("input-b");
    assert!(
        e.apply(&mut p, &changes, "test", None, None, true)
            .unwrap_err()
            .starts_with("4:")
    );
    assert!(p.writes.is_empty());
    p.set("microphone.volume", "user", json!(12));
    p.after_write = Some(("microphone.volume", "user", json!(99)));
    let run = e.apply(&mut p, &changes, "test", None, None, true).unwrap();
    assert_eq!(run.status, "partial");
    assert_eq!(p.writes, ["mouse.speed"]);
    assert_eq!(p.read("microphone.mute", "user").unwrap().value, true);
}
