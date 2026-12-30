//! Shared execution boundary for desktop workers and the console.
//! Provider calls are never made while an SQLite transaction is open.
#![forbid(unsafe_code)]
use domain::{
    DraftChange, ObservedValue, Profile, Run, RunItem, SettingsProvider, is_portable,
    needs_confirmation, order, validate, validate_target, validate_write,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use storage::{Store, WriteGuard, portable};
use uuid::Uuid;

pub struct Engine {
    store: Store,
    session: Vec<Run>,
    session_epoch: u64,
}

pub fn data_dir() -> Result<PathBuf, String> {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("3: Local application data is unavailable.")?;
    Ok(base.join("ControlSurface").join("v1"))
}

fn provider_error(error: String) -> String {
    if ["2:", "3:", "4:", "5:"]
        .iter()
        .any(|p| error.starts_with(p))
    {
        error
    } else {
        format!("3: {error}")
    }
}

fn read(p: &mut dyn SettingsProvider, id: &str, target: &str) -> Result<ObservedValue, String> {
    let value = p.read(id, target).map_err(provider_error)?;
    value.check(id, target)?;
    Ok(value)
}

fn recheck(p: &mut dyn SettingsProvider, before: &ObservedValue) -> Result<ObservedValue, String> {
    let now = read(p, &before.id, &before.target)?;
    if before.unchanged(&now) {
        Ok(now)
    } else {
        Err(format!(
            "4: {} changed to {}. Refresh and review again.",
            before.id, now.value
        ))
    }
}

// Both default microphone controls refer to the current input. Its endpoint ID
// lives in the scope, whereas an output is addressed by its target directly.
fn unmute_level(id: &str, requested: &Value) -> Option<&'static str> {
    if requested != false {
        return None;
    }
    match id {
        "audio.mute" => Some("audio.volume"),
        "microphone.mute" => Some("microphone.volume"),
        _ => None,
    }
}

fn same_scope(a: &ObservedValue, b: &ObservedValue) -> bool {
    a.raw.get("scope") == b.raw.get("scope")
}

impl Engine {
    pub fn open() -> Result<Self, String> {
        Self::open_at(&data_dir()?)
    }
    pub fn open_at(dir: &Path) -> Result<Self, String> {
        let store = Store::open(dir)?;
        let session_epoch = store.epoch()?;
        Ok(Self {
            store,
            session: Vec::new(),
            session_epoch,
        })
    }

    pub fn profiles(&self) -> Result<Vec<Profile>, String> {
        self.store.profiles()
    }
    pub fn profile_snapshot(&self) -> Result<storage::ProfileSnapshot, String> {
        self.store.profile_snapshot()
    }
    pub fn select_default(&mut self, selected: Option<(&str, &str)>) -> Result<(), String> {
        self.store.select_default(selected)
    }
    pub fn put_preference(&mut self, field: &str, value: &Value) -> Result<(), String> {
        self.store.put_preference(field, value)
    }
    pub fn change_profile(
        &mut self,
        old: Option<(&str, &str)>,
        next: Option<&Profile>,
    ) -> Result<Option<String>, String> {
        self.store
            .change_profile(old.map(|p| p.0), old.map(|p| p.1), next)
    }
    pub fn save_profile(&mut self, old: Option<&str>, profile: &Profile) -> Result<(), String> {
        self.store.save_profile(old, profile)
    }
    pub fn delete_profile(&mut self, name: &str) -> Result<(), String> {
        self.store.delete_profile(name)
    }
    pub fn import_profile(&mut self, path: &Path) -> Result<Profile, String> {
        let mut profile = portable::read(path)?;
        profile.name = profile.name.trim().to_owned();
        self.save_profile(None, &profile)?;
        Ok(profile)
    }
    pub fn export_profile(&self, name: &str, path: &Path, overwrite: bool) -> Result<(), String> {
        self.store.export_profile(name, path, overwrite)
    }
    pub fn get(&self, key: &str) -> Result<Option<Value>, String> {
        self.store.get(key)
    }
    pub fn put(&mut self, key: &str, value: &Value) -> Result<(), String> {
        self.store.put(key, value)
    }
    pub fn clear_data(&mut self) -> Result<(), String> {
        self.clear(true)
    }
    pub fn clear_history(&mut self) -> Result<(), String> {
        self.clear(false)
    }
    fn clear(&mut self, all: bool) -> Result<(), String> {
        self.store.clear(all)?;
        self.session.clear();
        self.session_epoch = self.store.epoch()?;
        Ok(())
    }
    pub fn history(&self) -> Result<Vec<Run>, String> {
        if self.retention()? != 0 {
            self.store.history()
        } else if self.store.epoch()? == self.session_epoch {
            Ok(self.session.clone())
        } else {
            Ok(Vec::new())
        }
    }
    pub fn retention(&self) -> Result<usize, String> {
        self.store.retention()
    }
    pub fn set_retention(&mut self, count: usize) -> Result<(), String> {
        self.store.set_retention(count)?;
        self.refresh_epoch()
    }
    fn refresh_epoch(&mut self) -> Result<(), String> {
        let epoch = self.store.epoch()?;
        if self.session_epoch != epoch {
            self.session.clear();
            self.session_epoch = epoch;
        }
        Ok(())
    }
    fn record(&mut self, lock: &WriteGuard, run: &Run, retention: usize) -> Result<(), String> {
        if retention == 0 {
            if let Some(existing) = self.session.iter_mut().find(|item| item.id == run.id) {
                *existing = run.clone();
            } else {
                self.session.insert(0, run.clone())
            }
            Ok(())
        } else {
            self.store.record(lock, run, retention)
        }
    }

    /// A crash may occur immediately before or immediately after a provider call.
    /// Even a matching reading cannot prove authorship. Never replay it or allow
    /// an automatic undo of an item that was not durably verified.
    pub fn recover(&mut self, p: &mut dyn SettingsProvider) -> Result<Vec<Run>, String> {
        let lock = self.store.lock()?;
        self.refresh_epoch()?;
        let retention = self.retention()?;
        let mut recovered = Vec::new();
        for mut run in self
            .history()?
            .into_iter()
            .filter(|r| r.status == "pending")
        {
            for item in &mut run.items {
                if item.status != "pending" {
                    continue;
                }
                let b = &item.before;
                item.error = Some(match read(p, &b.id, &b.target) {
                    Ok(now) => format!(
                        "Interrupted operation. Current reading is {}. Check before making changes.",
                        now.value
                    ),
                    Err(e) => format!("Interrupted operation. Cannot verify the result. {e}"),
                });
                item.status = "uncertain".into();
            }
            run.finish();
            self.record(&lock, &run, retention)?;
            recovered.push(run);
        }
        Ok(recovered)
    }

    /// Return actionable changes separately from explanations for preserved items.
    pub fn undo_plan(
        &self,
        p: &mut dyn SettingsProvider,
        id: &str,
    ) -> Result<(Vec<DraftChange>, Vec<String>), String> {
        let runs = self.history()?;
        let index = runs
            .iter()
            .position(|r| r.id == id)
            .ok_or("2: History entry does not exist.")?;
        let run = &runs[index];
        if run.status == "pending" {
            return Err("4: Review interrupted changes first.".into());
        }
        if run.undo_of.is_some() {
            return Err("4: This entry already describes a rollback.".into());
        }
        let mut changes = Vec::new();
        let mut skipped = Vec::new();
        for item in &run.items {
            let b = &item.before;
            let skip = |reason: &str| format!("{}: {reason}", b.id);
            let Some(after) = item.verified.as_ref().filter(|_| item.status == "verified") else {
                skipped.push(skip("No confirmed change."));
                continue;
            };
            // A saved status alone is not proof. Verify the recorded pair again,
            // including the owner behind a generic "user" target. A bad item
            // must not prevent a separate, valid item from being restored.
            if b.check(&b.id, &b.target).is_err()
                || after.check(&b.id, &b.target).is_err()
                || !same_scope(b, after)
            {
                skipped.push(skip("Cannot verify the original setting and target."));
                continue;
            }
            // Fold newer operations chronologically. A verified rollback resolves
            // only its own predecessor and only the setting it actually restored.
            let mut active = vec![id];
            for newer in runs[..index].iter().rev() {
                if let Some(later) = newer.items.iter().find(|i| i.before.same_key(b)) {
                    if later.status == "verified"
                        && newer.undo_of.is_some()
                        && newer.undo_of.as_deref() == active.last().copied()
                    {
                        active.pop();
                    } else if matches!(later.status.as_str(), "verified" | "pending" | "uncertain")
                    {
                        active.push(&newer.id);
                    }
                }
            }
            if active.first().copied() != Some(id) {
                skipped.push(skip("Already restored."));
                continue;
            }
            if active.len() != 1 {
                skipped.push(skip("Resolve the newer change first."));
                continue;
            }
            match read(p, &b.id, &b.target) {
                Err(e) => skipped.push(skip(&e)),
                Ok(now) if !same_scope(after, &now) => {
                    skipped.push(skip(
                        "The device or settings context changed. Kept the current value.",
                    ));
                }
                Ok(now) if !after.unchanged(&now) => {
                    let unit = match b.id.as_str() {
                        "audio.volume" | "microphone.volume" | "screen.brightness" => "%",
                        _ => "",
                    };
                    skipped.push(skip(&format!("Changed later. Kept {}{unit}.", now.value)));
                }
                Ok(now) => {
                    let change = DraftChange {
                        before: now,
                        value: b.original(),
                    };
                    if !change.is_noop() {
                        changes.push(change)
                    } else {
                        skipped.push(skip("Already at original value."))
                    }
                }
            }
        }
        Ok((changes, skipped))
    }

    /// `confirmed` is a separate acknowledgement of audible increases, unmuting and
    /// switches with a caution, such as filter keys or a wireless radio.
    /// A dry run does not enter this method. No write occurs before group preflight
    /// and a durable journal entry (or explicit memory-only session policy).
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        p: &mut dyn SettingsProvider,
        changes: &[DraftChange],
        source: &str,
        profile: Option<&str>,
        undo_of: Option<&str>,
        confirmed: bool,
    ) -> Result<Run, String> {
        let lock = self.store.lock()?;
        self.refresh_epoch()?;
        let retention = self.retention()?;
        if self.history()?.iter().any(|r| r.status == "pending") {
            return Err("4: Recover the interrupted operation first.".into());
        }
        let mut changes: Vec<_> = changes.iter().filter(|c| !c.is_noop()).cloned().collect();
        if changes.is_empty() {
            return Err("2: Nothing to apply.".into());
        }
        if let Some(id) = undo_of {
            let (eligible, _) = self.undo_plan(p, id)?;
            if !changes.iter().all(|c| {
                eligible
                    .iter()
                    .any(|e| e.before.unchanged(&c.before) && e.value == c.value)
            }) {
                return Err("4: Rollback eligibility changed. Review again.".into());
            }
        }
        let mut seen = BTreeSet::new();
        for change in &changes {
            let b = &change.before;
            b.check(&b.id, &b.target)?;
            validate_target(&b.id, &b.target, false)?;
            if is_portable(&b.target) {
                return Err("4: Select and confirm a local audio output.".into());
            }
            if undo_of.is_some() {
                validate_write(&b.id, &change.value)?
            } else {
                validate(&b.id, &change.value)?
            }
            if !seen.insert((&b.id, &b.target)) {
                return Err("2: Duplicate setting and target.".into());
            }
            if needs_confirmation(change) && !confirmed {
                return Err(match domain::caution(change) {
                    None => "4: Confirm the volume increase or unmute separately.",
                    Some(domain::Caution::Microphone) => {
                        "4: Confirm enabling the default microphone separately."
                    }
                    Some(domain::Caution::Proxy) => {
                        "4: Confirm changing LAN proxy settings separately."
                    }
                    Some(domain::Caution::Input) => {
                        "4: Confirm the change to typing or pointing separately."
                    }
                    Some(domain::Caution::Connection) => {
                        "4: Confirm the possible disconnection separately."
                    }
                    Some(domain::Caution::Protection) => {
                        "4: Confirm the reduced protection separately."
                    }
                }
                .into());
            }
        }
        changes.sort_by(|a, b| order(a).cmp(&order(b)));
        let mut levels = BTreeMap::new();
        for change in &mut changes {
            let b = &change.before;
            p.validate(&b.id, &b.target, &change.value)
                .map_err(provider_error)?;
            if let Some(id) = unmute_level(&b.id, &change.value) {
                let level = read(p, id, &b.target)?;
                if !same_scope(b, &level) {
                    return Err("4: Audio device changed. Refresh and review again.".into());
                }
                levels.insert((id.to_owned(), b.target.clone()), level);
            }
            change.before = recheck(p, b)?;
        }
        let mut run = Run {
            id: Uuid::new_v4().to_string(),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            source: source.to_owned(),
            profile: profile.map(str::to_owned),
            undo_of: undo_of.map(str::to_owned),
            items: changes
                .into_iter()
                .map(|change| RunItem {
                    before: change.before,
                    requested: change.value,
                    verified: None,
                    status: "skipped".into(),
                    error: None,
                })
                .collect(),
            status: "pending".into(),
        };
        for index in 0..run.items.len() {
            run.items[index].status = "pending".into();
            self.record(&lock, &run, retention).map_err(|e| {
                if index == 0 {
                    e
                } else {
                    format!("5: Recording failed after earlier changes. {e}")
                }
            })?;
            let item = &mut run.items[index];
            let b = &item.before;
            let result = (|| {
                if let Some(id) = unmute_level(&b.id, &item.requested) {
                    let expected = levels
                        .get(&(id.to_owned(), b.target.clone()))
                        .ok_or("4: Cannot verify volume before unmuting.")?;
                    if !same_scope(b, expected) {
                        return Err("4: Audio device changed. Refresh and review again.".into());
                    }
                    recheck(p, expected)?;
                }
                recheck(p, b)?;
                p.validate(&b.id, &b.target, &item.requested)
                    .map_err(provider_error)
            })();
            if let Err(e) = result {
                item.status = "failed".into();
                item.error = Some(e);
            } else {
                let write = p.write_checked(b, &item.requested);
                let readback = read(p, &b.id, &b.target);
                match (write, readback) {
                    (Ok(()), Ok(now))
                        if same_scope(b, &now) && p.verified(&now, &item.requested) =>
                    {
                        if matches!(b.id.as_str(), "audio.volume" | "microphone.volume") {
                            levels.insert((b.id.clone(), b.target.clone()), now.clone());
                        }
                        item.status = "verified".into();
                        item.verified = Some(now);
                    }
                    (Err(e), Ok(now)) if now.unchanged(b) && !e.starts_with("5:") => {
                        item.status = "failed".into();
                        item.error = Some(e);
                    }
                    (result, reading) => {
                        item.status = "uncertain".into();
                        item.error = Some(
                            result
                                .err()
                                .or_else(|| reading.as_ref().err().cloned())
                                .unwrap_or_else(|| {
                                    "Readback differs from the request. Check the current setting."
                                        .into()
                                }),
                        );
                        item.verified = reading.ok();
                    }
                }
            }
            if item.status != "verified" {
                break;
            }
            // Before starting the next item, the next record() persists this
            // verification together with the next pending item, in one commit.
        }
        run.finish();
        self.record(&lock, &run, retention).map_err(|e| {
            format!("5: Cannot commit the final outcome. Review interrupted operations. {e}")
        })?;
        Ok(run)
    }
}

#[cfg(test)]
mod tests;
