//! Per-user SQLite persistence. Every mutation is serialized with the same OS
//! file lock that protects provider writes. Read-only clients can still inspect history.
pub mod portable;
mod sqlite;
use domain::{Profile, Run, normalize, validate_profile};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use sqlite::Db;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
};

pub struct Store {
    db: Db,
    dir: PathBuf,
}

/// Local tokens are deliberately outside the portable profile format. Legacy
/// rows start at revision zero and get a unique token on their next save.
pub struct ProfileSnapshot {
    pub profiles: Vec<Profile>,
    pub revisions: BTreeMap<String, String>,
    pub default_name: Option<String>,
}

const REVISIONS: &str = "profileRevisions";
const STALE: &str = "4: This profile changed in another window. Reopen it before continuing.";

fn encode<T: Serialize>(v: &T) -> Result<String, String> {
    serde_json::to_string(v).map_err(|_| "Could not serialize local data.".into())
}
fn decode<T: DeserializeOwned>(s: String) -> Result<T, String> {
    serde_json::from_str(&s)
        .map_err(|_| "Invalid local data. Back up the data folder before restoring it.".into())
}

pub struct WriteGuard(File);
impl Drop for WriteGuard {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(|_| "3: Cannot create the app data folder.")?;
        let path = dir.join("data.sqlite3");
        let store = Self {
            db: Db::open(&path)?,
            dir: dir.to_owned(),
        };
        let db = &store.db;
        db.execute("PRAGMA trusted_schema = OFF", &[])?;
        db.execute("PRAGMA secure_delete = ON", &[])?;
        db.execute("PRAGMA synchronous = FULL", &[])?;
        if db.query("PRAGMA user_version", &[])? == ["0"] {
            let _guard = store.lock()?;
            if db.query("PRAGMA user_version", &[])? == ["0"] {
                // v1 only initializes empty databases. Never migrate unknown data
                // in place. Future schema upgrades must back up the old DB first.
                if !db
                    .query("SELECT name FROM sqlite_master LIMIT 1", &[])?
                    .is_empty()
                {
                    return Err(
                        "Unrecognized database. Back up the data folder before restoring it."
                            .into(),
                    );
                }
                db.transaction(||{
                    db.execute("CREATE TABLE profiles (key TEXT PRIMARY KEY, body TEXT NOT NULL)",&[])?;
                    db.execute("CREATE TABLE kv (key TEXT PRIMARY KEY, body TEXT NOT NULL)",&[])?;
                    db.execute("CREATE TABLE runs (seq INTEGER PRIMARY KEY, id TEXT UNIQUE NOT NULL, body TEXT NOT NULL)",&[])?;
                    db.execute("CREATE TABLE policy (retention INTEGER NOT NULL, epoch INTEGER NOT NULL)",&[])?;
                    db.execute("INSERT INTO policy VALUES(30,0)",&[])?;
                    db.execute("PRAGMA user_version = 1",&[])
                })?;
            }
        }
        if db.query("PRAGMA user_version", &[])? != ["1"] {
            return Err(
                "Unsupported database version. Open it with a compatible app version.".into(),
            );
        }
        if db.query("PRAGMA quick_check(1)", &[])? != ["ok"] {
            return Err("Damaged database. Restore a backup before applying changes.".into());
        }
        store.retention()?;
        Ok(store)
    }

    pub fn lock(&self) -> Result<WriteGuard, String> {
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.dir.join("writer.lock"))
            .map_err(|_| "3: Cannot create the writer lock.")?;
        file.try_lock()
            .map_err(|_| "4: Another operation is in progress. Try again when it finishes.")?;
        Ok(WriteGuard(file))
    }

    pub fn get(&self, key: &str) -> Result<Option<Value>, String> {
        self.db
            .query("SELECT body FROM kv WHERE key=?1", &[key])?
            .into_iter()
            .next()
            .map(decode)
            .transpose()
    }
    pub fn put(&self, key: &str, value: &Value) -> Result<(), String> {
        let _guard = self.lock()?;
        self.put_locked(key, value)
    }
    fn put_locked(&self, key: &str, value: &Value) -> Result<(), String> {
        self.db.execute(
            "INSERT OR REPLACE INTO kv VALUES(?1,?2)",
            &[key, &encode(value)?],
        )
    }
    /// A window changing its theme must not write back a stale default profile.
    pub fn put_preference(&self, field: &str, value: &Value) -> Result<(), String> {
        let _guard = self.lock()?;
        let mut prefs = self.preferences()?;
        prefs[field] = value.clone();
        self.put_locked("preferences", &prefs)
    }
    fn preferences(&self) -> Result<Value, String> {
        let prefs = self
            .get("preferences")?
            .unwrap_or_else(|| serde_json::json!({}));
        if !prefs.is_object() {
            return Err("Invalid local preferences.".into());
        }
        Ok(prefs)
    }
    fn revisions(&self) -> Result<BTreeMap<String, String>, String> {
        self.get(REVISIONS)?
            .map(serde_json::from_value)
            .transpose()
            .map(|map| map.unwrap_or_default())
            .map_err(|_| "Invalid profile revisions.".into())
    }
    pub fn profile_snapshot(&self) -> Result<ProfileSnapshot, String> {
        self.db.snapshot(|| {
            let profiles = self.profiles()?;
            let mut revisions = self.revisions()?;
            for p in &profiles {
                revisions.entry(p.name.clone()).or_default();
            }
            let prefs = self.preferences()?;
            let default_name = prefs["defaults"]
                .as_str()
                .filter(|name| {
                    profiles
                        .iter()
                        .any(|p| p.name == *name && !p.settings.is_empty())
                        && revisions.get(*name).is_some_and(|id| {
                            id == prefs["defaultRevision"].as_str().unwrap_or_default()
                        })
                })
                .map(str::to_owned);
            Ok(ProfileSnapshot {
                profiles,
                revisions,
                default_name,
            })
        })
    }
    pub fn select_default(&self, selected: Option<(&str, &str)>) -> Result<(), String> {
        let _guard = self.lock()?;
        let mut prefs = self.preferences()?;
        if let Some((name, revision)) = selected {
            let profile = self.profile(name)?;
            if profile.name != name
                || profile.settings.is_empty()
                || self
                    .revisions()?
                    .get(name)
                    .map(String::as_str)
                    .unwrap_or_default()
                    != revision
            {
                return Err(STALE.into());
            }
        }
        prefs["defaults"] = serde_json::json!(selected.map(|s| s.0));
        prefs["defaultRevision"] = serde_json::json!(selected.map(|s| s.1));
        self.put_locked("preferences", &prefs)
    }
    pub fn profiles(&self) -> Result<Vec<Profile>, String> {
        self.db
            .query("SELECT body FROM profiles ORDER BY key", &[])?
            .into_iter()
            .map(|r| {
                let profile = decode(r)?;
                validate_profile(&profile, false)?;
                Ok(profile)
            })
            .collect()
    }
    pub fn profile(&self, name: &str) -> Result<Profile, String> {
        let value = self
            .db
            .query(
                "SELECT body FROM profiles WHERE key=?1",
                &[&normalize(name)],
            )?
            .into_iter()
            .next()
            .ok_or("2: Profile does not exist.")?;
        let profile = decode(value)?;
        validate_profile(&profile, false)?;
        Ok(profile)
    }
    pub fn save_profile(&self, old: Option<&str>, profile: &Profile) -> Result<(), String> {
        self.change_profile(old, None, Some(profile)).map(drop)
    }
    pub fn delete_profile(&self, name: &str) -> Result<(), String> {
        self.change_profile(Some(name), None, None).map(drop)
    }
    pub fn change_profile(
        &self,
        old: Option<&str>,
        expected: Option<&str>,
        next: Option<&Profile>,
    ) -> Result<Option<String>, String> {
        if let Some(profile) = next {
            validate_profile(profile, false)?;
        }
        let _guard = self.lock()?;
        self.db.transaction(|| {
            let mut revisions = self.revisions()?;
            let old = old.map(|name| self.profile(name)).transpose()?;
            if let Some(old) = &old {
                if expected.is_some_and(|id| {
                    id != revisions
                        .get(&old.name)
                        .map(String::as_str)
                        .unwrap_or_default()
                }) {
                    return Err(STALE.into());
                }
                self.db.execute(
                    "DELETE FROM profiles WHERE key=?1",
                    &[&normalize(&old.name)],
                )?;
            }
            let mut next = next.cloned();
            if let Some(profile) = next.as_mut() {
                profile.name = profile.name.trim().to_owned();
                self.insert_profile(profile)?;
            }
            self.update_profile_links(&mut revisions, old.as_ref(), next.as_ref())?;
            Ok(next.and_then(|p| revisions.remove(&p.name)))
        })
    }
    fn insert_profile(&self, profile: &Profile) -> Result<(), String> {
        let key = normalize(&profile.name);
        if !self
            .db
            .query("SELECT key FROM profiles WHERE key=?1", &[&key])?
            .is_empty()
        {
            return Err("2: A profile with this name already exists.".into());
        }
        self.db.execute(
            "INSERT INTO profiles VALUES(?1,?2)",
            &[&key, &encode(profile)?],
        )
    }
    // Keep references and revision tokens in the same commit as the profile.
    fn update_profile_links(
        &self,
        revisions: &mut BTreeMap<String, String>,
        old: Option<&Profile>,
        next: Option<&Profile>,
    ) -> Result<(), String> {
        let previous = old
            .and_then(|p| revisions.remove(&p.name))
            .unwrap_or_default();
        if let Some(p) = next {
            let id = self
                .db
                .query("SELECT hex(randomblob(16))", &[])?
                .pop()
                .ok_or("Missing profile revision.")?;
            revisions.insert(p.name.clone(), id);
        }
        self.put_locked(REVISIONS, &serde_json::json!(revisions))?;
        let Some(old) = old else { return Ok(()) };
        let usable = next.filter(|p| !p.settings.is_empty());
        let mut prefs = self.preferences()?;
        if prefs["defaults"] == old.name
            && prefs["defaultRevision"].as_str().unwrap_or_default() == previous
        {
            prefs["defaults"] = serde_json::json!(usable.map(|p| &p.name));
            prefs["defaultRevision"] =
                serde_json::json!(usable.and_then(|p| revisions.get(&p.name)));
            self.put_locked("preferences", &prefs)?;
        }
        if let Some(mut rules) = self.get("automations")? {
            let mut changed = false;
            for rule in rules
                .as_array_mut()
                .ok_or("Invalid automation rules.")?
                .iter_mut()
                .filter(|r| r["profile"] == old.name)
            {
                rule["profile"] = serde_json::json!(next.map_or("", |p| p.name.as_str()));
                if usable.is_none() {
                    rule["enabled"] = Value::Bool(false);
                }
                changed = true;
            }
            if changed {
                self.put_locked("automations", &rules)?;
            }
        }
        Ok(())
    }
    pub fn export_profile(&self, name: &str, path: &Path, overwrite: bool) -> Result<(), String> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty())
            && fs::canonicalize(parent).ok() == fs::canonicalize(&self.dir).ok()
        {
            return Err("2: Choose a destination outside the app data folder.".into());
        }
        portable::write(&self.profile(name)?, path, overwrite)
    }
    pub fn history(&self) -> Result<Vec<Run>, String> {
        self.db
            .query("SELECT body FROM runs ORDER BY seq DESC", &[])?
            .into_iter()
            .map(decode)
            .collect()
    }
    /// Rewriting a run updates it in place. Keep insert order even across clock changes.
    pub fn record(&self, _guard: &WriteGuard, run: &Run, retention: usize) -> Result<(), String> {
        if retention == 0 {
            return Err("History is disabled.".into());
        }
        self.db.transaction(||{
            self.db.execute("INSERT INTO runs (id,body) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET body=excluded.body",&[&run.id,&encode(run)?])?;
            if run.status!="pending" {self.trim(retention)?}
            Ok(())
        })
    }
    fn trim(&self, count: usize) -> Result<(), String> {
        self.db.execute(
            "DELETE FROM runs WHERE seq NOT IN (SELECT seq FROM runs ORDER BY seq DESC LIMIT ?1)",
            &[&count.to_string()],
        )
    }
    pub fn retention(&self) -> Result<usize, String> {
        let values = self.db.query("SELECT retention FROM policy", &[])?;
        match values.as_slice() {
            [s] => match s.parse::<usize>() {
                Ok(n @ (0 | 10 | 30 | 100)) => Ok(n),
                _ => Err("Invalid retention policy.".into()),
            },
            _ => Err("Missing retention policy.".into()),
        }
    }
    pub fn epoch(&self) -> Result<u64, String> {
        self.db
            .query("SELECT epoch FROM policy", &[])?
            .first()
            .and_then(|s| s.parse().ok())
            .ok_or("Invalid history epoch.".into())
    }
    pub fn set_retention(&self, count: usize) -> Result<(), String> {
        if !matches!(count, 0 | 10 | 30 | 100) {
            return Err("2: Select 0, 10, 30, or 100 runs.".into());
        }
        let _guard = self.lock()?;
        if self.history()?.iter().any(|r| r.status == "pending") {
            return Err("4: Review interrupted changes before changing history retention.".into());
        }
        self.db.transaction(|| {
            self.db.execute(
                "UPDATE policy SET retention=?1,epoch=epoch+1 WHERE retention!=?1",
                &[&count.to_string()],
            )?;
            self.trim(count)
        })
    }
    pub fn clear(&self, all: bool) -> Result<(), String> {
        let _guard = self.lock()?;
        self.db.transaction(|| {
            self.db.execute("DELETE FROM runs", &[])?;
            self.db.execute("UPDATE policy SET epoch=epoch+1", &[])?;
            if all {
                self.db.execute("DELETE FROM profiles", &[])?;
                self.db.execute("DELETE FROM kv", &[])?;
                self.db.execute("UPDATE policy SET retention=30", &[])?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn example(name: &str) -> Profile {
        Profile {
            name: name.into(),
            settings: vec![domain::Setting {
                id: "mouse.speed".into(),
                target: "user".into(),
                value: json!(8),
            }],
        }
    }

    #[test]
    fn a_reused_profile_name_never_inherits_a_default_or_a_pending_edit() {
        let dir = tempfile::tempdir().unwrap();
        let a = Store::open(dir.path()).unwrap();
        let b = Store::open(dir.path()).unwrap();
        let first = example("Work");
        a.save_profile(None, &first).unwrap();
        let saved = a.profile_snapshot().unwrap();
        let id = &saved.revisions["Work"];
        a.select_default(Some(("Work", id))).unwrap();
        a.put("automations", &json!([{"profile":"Work", "enabled":true}]))
            .unwrap();
        b.delete_profile("Work").unwrap();
        b.save_profile(None, &first).unwrap();
        a.put_preference("theme", &json!("dark")).unwrap();
        let current = a.profile_snapshot().unwrap();
        assert_ne!(&current.revisions["Work"], id);
        assert_eq!(current.default_name, None);
        assert_eq!(a.get("automations").unwrap().unwrap()[0]["enabled"], false);
        assert_eq!(a.select_default(Some(("Work", id))).unwrap_err(), STALE);
        for replacement in [None, Some(&example("New name"))] {
            assert_eq!(
                a.change_profile(Some("Work"), Some(id), replacement)
                    .unwrap_err(),
                STALE
            );
        }
        assert_eq!(a.profile("Work").unwrap(), first);
    }

    #[test]
    fn legacy_defaults_follow_rename_and_atomic_rollback_preserves_all_links() {
        let dir = tempfile::tempdir().unwrap();
        let a = Store::open(dir.path()).unwrap();
        let b = Store::open(dir.path()).unwrap();
        // v0.3.0 rows had no revision metadata.
        a.insert_profile(&example("Old")).unwrap();
        a.put("preferences", &json!({"defaults":"Old","theme":"dark"}))
            .unwrap();
        a.put("automations", &json!([{"profile":"Old","enabled":true}]))
            .unwrap();
        let initial = a.profile_snapshot().unwrap();
        assert_eq!(initial.default_name.as_deref(), Some("Old"));
        let new = example("جدید");
        b.change_profile(Some("Old"), Some(&initial.revisions["Old"]), Some(&new))
            .unwrap();
        let current = a.profile_snapshot().unwrap();
        assert_eq!(current.default_name.as_deref(), Some("جدید"));
        assert_eq!(a.get("automations").unwrap().unwrap()[0]["profile"], "جدید");
        assert_eq!(a.get("preferences").unwrap().unwrap()["theme"], "dark");
        let revision = &current.revisions["جدید"];
        // Fail after the profile and preferences have been written.
        b.put("automations", &json!({})).unwrap();
        assert!(
            a.change_profile(Some("جدید"), Some(revision), None)
                .is_err()
        );
        let restored = b.profile_snapshot().unwrap();
        assert_eq!(restored.default_name, current.default_name);
        assert_eq!(restored.revisions, current.revisions);
        assert_eq!(restored.profiles, vec![new]);
    }
    #[test]
    fn rejects_second_writer_and_preserves_duplicate_name_edits() {
        let dir = tempfile::tempdir().unwrap();
        let a = Store::open(dir.path()).unwrap();
        let b = Store::open(dir.path()).unwrap();
        let lock = a.lock().unwrap();
        assert!(b.put("abc", &json!("no")).unwrap_err().starts_with("4:"));
        drop(lock);
        b.put("abc", &json!("ok")).unwrap();
        assert_eq!(a.get("abc").unwrap(), Some(json!("ok")));
        let mut profile = Profile {
            name: "One".into(),
            settings: Vec::new(),
        };
        a.save_profile(None, &profile).unwrap();
        profile.name = "Two's  نمونه".into();
        a.save_profile(None, &profile).unwrap();
        profile.name = " TWO'S نمونه ".into();
        assert!(b.save_profile(Some("One"), &profile).is_err());
        assert_eq!(a.profiles().unwrap().len(), 2);
        b.delete_profile("one").unwrap();
        assert_eq!(a.profiles().unwrap().len(), 1);
    }
    #[test]
    fn corrupted_database_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.sqlite3");
        let bytes = b"not a database and must not be overwritten";
        std::fs::write(&path, bytes).unwrap();
        assert!(Store::open(dir.path()).is_err());
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}
