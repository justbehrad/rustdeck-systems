use crate::{edit::Editor, history::History};
use application::Engine;
use deck_windows::{Output, WindowsProvider};
use domain::{DraftChange, ObservedValue, Profile, Run, Setting, SettingsProvider};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
type Fallible<T> = Result<T, String>;
pub struct App {
    pub net: crate::internet::Internet,
    pub engine: Engine,
    pub provider: WindowsProvider,
    pub profiles: Vec<Profile>,
    pub(crate) profile_revisions: BTreeMap<String, String>,
    pub runs: Vec<Run>,
    pub obs: BTreeMap<String, Fallible<ObservedValue>>,
    pub info: BTreeMap<String, Fallible<String>>,
    pub outputs: Vec<Output>,
    pub inputs: Option<Fallible<Vec<deck_windows::Input>>>,
    pub target: String,
    pub fa: bool,
    pub prefs: Value,
    pub pins: Vec<String>,
    pub editing_pins: bool,
    pub control_filter: usize,
    pub control_status: usize,
    pub look: Value,
    pub page: String,
    pub back: Vec<String>,
    pub forward: Vec<String>,
    pub focus: String,
    pub draft: Vec<DraftChange>,
    pub excluded: BTreeSet<usize>,
    pub review: bool,
    pub source: Option<String>,
    pub undo: Option<String>,
    pub skipped: Vec<String>,
    pub notice: String,
    pub suggestion: Option<usize>,
    pub edit: Editor,
    pub hist: History,
    pub sort: bool,
    pub battery: Option<bool>,
    pub mapping: Option<Profile>,
    pub pending: Vec<DraftChange>,
    pub conflicts: Vec<String>,
    pub maps: BTreeMap<String, String>,
    pub system_fa: bool,
    pub disabled: bool,
    subscription: Option<deck_windows::Subscription>,
}
fn capture_controls() -> impl Iterator<Item = &'static str> {
    catalog::entries()
        .iter()
        .filter(|e| e.kind == "direct" && e.category == "audio" && e.id.starts_with("microphone."))
        .map(|e| e.id)
}
fn pins() -> Vec<String> {
    ["audio.volume", "mouse.speed", "display", "bluetooth"]
        .map(String::from)
        .to_vec()
}
impl App {
    pub fn new(req: &Value) -> Fallible<Self> {
        let mut engine = Engine::open()?;
        let mut provider = WindowsProvider::new()?;
        let recovered = engine.recover(&mut provider)?;
        let prefs = engine.get("preferences")?.unwrap_or(json!({}));
        let saved = engine
            .get("pins")?
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_else(pins);
        let mut s = Self {
            net: crate::internet::Internet::default(),
            engine,
            provider,
            prefs,
            pins: saved,
            editing_pins: false,
            control_filter: 0,
            control_status: 0,
            profiles: vec![],
            profile_revisions: BTreeMap::new(),
            runs: vec![],
            obs: BTreeMap::new(),
            info: BTreeMap::new(),
            outputs: vec![],
            inputs: None,
            target: String::new(),
            fa: false,
            look: Value::Null,
            page: "home".into(),
            back: vec![],
            forward: vec![],
            focus: String::new(),
            draft: vec![],
            excluded: BTreeSet::new(),
            review: false,
            source: None,
            undo: None,
            skipped: vec![],
            notice: String::new(),
            suggestion: None,
            edit: Editor::default(),
            hist: History::default(),
            sort: false,
            battery: None,
            mapping: None,
            pending: vec![],
            conflicts: vec![],
            maps: BTreeMap::new(),
            system_fa: req["fa"] == true,
            disabled: false,
            subscription: deck_windows::subscribe(
                req["hwnd"].as_i64().unwrap_or_default() as isize,
                0x8001,
            )
            .ok(),
        };
        s.page = opening_page(&s.prefs, std::env::args().any(|a| a == "--settings")).into();
        s.appearance();
        s.refresh();
        s.power_change(s.battery)?;
        if !recovered.is_empty() {
            s.notice = s.t(
                "An interrupted run was checked. Inspect History before applying again.",
                "اجرای ناتمام بررسی شد. پیش از اعمال دوباره، تاریخچه را بررسی کنید.",
            )
        }
        Ok(s)
    }
    fn appearance(&mut self) {
        if let Some(path) = ui::look::path()
            && let Ok(v) = ui::look::load(&path)
        {
            self.look = v
        }
        let launch = ui::look::language();
        let language = self.prefs["lang"]
            .as_str()
            .filter(|v| *v != "auto")
            .or_else(|| self.look["language"].as_str())
            .unwrap_or(&launch);
        self.fa = match language {
            "fa" => true,
            "en" => false,
            _ => self.system_fa,
        };
    }
    pub fn t(&self, en: &str, fa: &str) -> String {
        if self.fa { fa } else { en }.into()
    }
    pub fn name(&self, id: &str) -> String {
        catalog::find(id)
            .map(|e| e.title(self.fa))
            .unwrap_or(id)
            .to_owned()
    }
    pub fn output_name(&self, id: &str) -> String {
        if id == "user" {
            return self.t("Current user", "کاربر فعلی");
        }
        if let Some((i, o)) = self.outputs.iter().enumerate().find(|(_, o)| o.id == id) {
            if self.outputs.iter().filter(|x| x.name == o.name).count() > 1 {
                format!("{} · {}", o.name, i + 1)
            } else {
                o.name.clone()
            }
        } else {
            self.t("Disconnected output", "خروجی قطع شده")
        }
    }
    pub fn go(&mut self, page: &str) {
        if page != self.page {
            self.back
                .push(std::mem::replace(&mut self.page, page.into()));
            self.forward.clear();
        }
        self.focus.clear();
        self.editing_pins = false;
    }
    pub(crate) fn refresh_audio(&mut self) {
        // The default capture endpoint is scoped by the provider, never by the selected output.
        for id in capture_controls() {
            self.obs.insert(id.into(), self.provider.read(id, "user"));
        }
        if self.page == "audio" && self.inputs.is_some() {
            self.inputs = Some(self.provider.inputs());
        }
        let result = self.provider.outputs();
        let why = result.as_ref().err().cloned();
        self.outputs = result.unwrap_or_default();
        if self.target.is_empty()
            && let Some(o) = self.outputs.iter().find(|o| o.default)
        {
            self.target = o.id.clone();
        }
        for id in ["audio.volume", "audio.mute"] {
            let v = if self.target.is_empty() {
                Err(why
                    .clone()
                    .unwrap_or_else(|| self.t("No active output", "خروجی فعال نیست")))
            } else {
                self.provider.read(id, &self.target)
            };
            self.obs.insert(id.into(), v);
        }
    }
    fn refresh(&mut self) {
        if self.page == "network" {
            self.net.reload();
        }
        self.refresh_audio();
        for entry in catalog::entries()
            .iter()
            .filter(|e| e.kind == "direct" && e.category != "audio")
        {
            if entry.id.starts_with("radio.")
                && !matches!(
                    self.page.as_str(),
                    "controls" | "devices" | "network" | "profiles" | "editor" | "diagnostics"
                )
                && !self.pins.iter().any(|id| id == entry.id)
            {
                self.obs.remove(entry.id);
                continue;
            }
            self.obs
                .insert(entry.id.into(), self.provider.read(entry.id, "user"));
        }
        self.info = self.provider.info_localized(self.fa).into_iter().collect();
        self.hist.checked = crate::history::now();
        self.battery = deck_windows::power().ok().flatten();
    }
    pub fn observed(&self, id: &str) -> Option<&ObservedValue> {
        self.obs.get(id)?.as_ref().ok()
    }
    fn edit_value(&mut self, id: &str, val: &str) -> Fallible<()> {
        if self.undo.is_some() {
            return Err(self.t(
                "Finish or discard the undo preview first.",
                "ابتدا مرور بازگشت را تمام کنید.",
            ));
        }
        let before = self.observed(id).ok_or("3: No reading")?.clone();
        let value = match val {
            "true" => json!(true),
            "false" => json!(false),
            "page" if id == "mouse.lines" => json!({"mode":"page"}),
            _ => {
                let n = val
                    .parse::<u32>()
                    .map_err(|_| self.t("Enter a whole number.", "یک عدد صحیح وارد کنید."))?;
                if id == "mouse.lines" {
                    json!({"mode":"lines","count":n})
                } else {
                    json!(n)
                }
            }
        };
        domain::validate(id, &value)?;
        self.draft = domain::merge_drafts(&self.draft, &[DraftChange { before, value }], true);
        self.excluded.clear();
        self.source = None;
        if self.draft.is_empty() {
            self.review = false
        }
        Ok(())
    }
    pub fn template(&self, i: usize) -> Profile {
        let setting = |id: &str, value: Value| Setting {
            id: id.into(),
            target: if id.starts_with("audio.") {
                if self.target.is_empty() {
                    "output:1".into()
                } else {
                    self.target.clone()
                }
            } else {
                "user".into()
            },
            value,
        };
        match i {
            0 => Profile {
                name: self.t("Presentation", "ارائه"),
                settings: vec![
                    setting("audio.volume", json!(32)),
                    setting("mouse.speed", json!(7)),
                    setting("mouse.lines", json!({"mode":"lines","count":2})),
                ],
            },
            1 => Profile {
                name: self.t("Silent study", "مطالعه بی‌صدا"),
                settings: vec![
                    setting("audio.mute", json!(true)),
                    setting("mouse.lines", json!({"mode":"lines","count":6})),
                ],
            },
            _ => Profile {
                name: self.t("Daily work", "کار روزانه"),
                settings: self
                    .obs
                    .values()
                    .filter_map(|v| v.as_ref().ok())
                    .map(|v| setting(&v.id, v.value.clone()))
                    .collect(),
            },
        }
    }
    pub fn unmapped(&self) -> Vec<String> {
        self.mapping
            .iter()
            .flat_map(|p| &p.settings)
            .filter(|s| s.target != "user" && !self.outputs.iter().any(|o| o.id == s.target))
            .map(|s| s.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    fn profile(&mut self, p: Profile) -> Fallible<()> {
        if self.undo.is_some() {
            return Err(self.t(
                "Finish the undo preview first.",
                "ابتدا مرور بازگشت را تمام کنید.",
            ));
        }
        self.maps.clear();
        self.mapping = Some(p);
        self.suggestion = None;
        if self.unmapped().is_empty() {
            self.preview()?
        }
        Ok(())
    }
    fn preview(&mut self) -> Fallible<()> {
        let Some(profile) = self.mapping.clone() else {
            return Ok(());
        };
        self.pending.clear();
        self.conflicts.clear();
        self.skipped.clear();
        for s in &profile.settings {
            let target = self.maps.get(&s.target).unwrap_or(&s.target);
            if target.is_empty() {
                self.skipped.push(format!(
                    "{} · {}",
                    self.name(&s.id),
                    self.t("Skipped", "کنار گذاشته شد")
                ));
                continue;
            }
            if self
                .pending
                .iter()
                .any(|c| c.before.id == s.id && c.before.target == *target)
            {
                return Err(self.t(
                    "Choose distinct outputs for this profile.",
                    "خروجی‌های متفاوت انتخاب کنید.",
                ));
            }
            let before = match self.provider.read(&s.id, target) {
                Ok(before) => before,
                // One setting this computer cannot read must not block the others.
                Err(e) if !s.id.starts_with("audio.") => {
                    self.skipped.push(format!(
                        "{} · {} · {}",
                        self.name(&s.id),
                        self.t("Skipped", "کنار گذاشته شد"),
                        self.local_error(&e)
                    ));
                    continue;
                }
                Err(e) => return Err(e),
            };
            if let Some(d) = self.draft.iter().find(|d| d.before.same_key(&before))
                && d.value != s.value
            {
                self.conflicts.push(format!(
                    "{}   {}  /  {}",
                    self.name(&s.id),
                    self.display(&s.id, &d.value),
                    self.display(&s.id, &s.value)
                ));
            }
            self.pending.push(DraftChange {
                before,
                value: s.value.clone(),
            });
        }
        if self.conflicts.is_empty() {
            self.merge(true)
        }
        Ok(())
    }
    fn merge(&mut self, replace: bool) {
        self.source = self.mapping.take().map(|p| p.name);
        self.draft = domain::merge_drafts(&self.draft, &self.pending, replace);
        self.pending.clear();
        self.conflicts.clear();
        self.excluded.clear();
        self.review = !self.draft.is_empty();
        if !self.review {
            self.notice = if self.skipped.is_empty() {
                self.t(
                    "Already matches the current settings.",
                    "با وضعیت فعلی مطابق است.",
                )
            } else {
                self.skipped.join("\n")
            }
        }
    }
    fn discard(&mut self) {
        self.draft.clear();
        self.review = false;
        self.excluded.clear();
        self.skipped.clear();
        self.source = None;
        self.undo = None;
    }
    fn undo_plan(&mut self, id: &str) -> Fallible<()> {
        if !self.draft.is_empty() {
            return Err(self.t(
                "Save or discard the current draft first.",
                "ابتدا پیش‌نویس فعلی را ذخیره کنید یا کنار بگذارید.",
            ));
        }
        let (draft, skipped) = self.engine.undo_plan(&mut self.provider, id)?;
        self.draft = draft;
        self.skipped = skipped;
        self.review = true;
        self.undo = Some(id.into());
        self.source = None;
        Ok(())
    }
    pub fn selected(&self) -> Vec<DraftChange> {
        self.draft
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.excluded.contains(i))
            .map(|(_, x)| x.clone())
            .collect()
    }
    fn apply(&mut self, confirmed: bool) -> Fallible<()> {
        if !self.review || self.mapping.is_some() {
            return Err("4: Review required".into());
        }
        let selected = self.selected();
        let src = if self.undo.is_some() {
            "undo"
        } else if self.source.is_some() {
            "profile"
        } else {
            "manual"
        };
        let run = self.engine.apply(
            &mut self.provider,
            &selected,
            src,
            self.source.as_deref(),
            self.undo.as_deref(),
            confirmed,
        )?;
        self.draft.retain(|d| {
            !run.items
                .iter()
                .any(|it| it.status == "verified" && it.before.same_key(&d.before))
        });
        let count = run
            .items
            .iter()
            .filter(|it| it.status == "verified")
            .count();
        self.notice = if self.fa {
            format!(
                "{count} تغییر {}.",
                if self.undo.is_some() {
                    "بازگشت"
                } else {
                    "تأیید شد"
                }
            )
        } else {
            format!(
                "{count} {}.",
                if self.undo.is_some() {
                    "restored"
                } else {
                    "verified"
                }
            )
        };
        if !self.skipped.is_empty() {
            self.notice
                .push_str(&format!("  {}", self.skipped.join(" · ")))
        }
        self.excluded.clear();
        self.refresh();
        if run.status == "verified" {
            self.review = false;
            if self.draft.is_empty() {
                self.discard()
            }
        } else {
            self.notice.push_str(&self.t(
                " Check History for incomplete items.",
                " تاریخچه را برای موارد ناتمام بررسی کنید.",
            ));
            self.review = false;
            self.go("history");
            self.history_action(&format!("hist:run:{}", run.id), "")?;
        }
        Ok(())
    }
    fn move_pin(&mut self, i: usize, j: usize) -> Fallible<()> {
        if i < self.pins.len() && j < self.pins.len() {
            let pin = self.pins.remove(i);
            self.pins.insert(j, pin);
            self.engine.put("pins", &json!(self.pins))?;
        }
        Ok(())
    }
    fn act(&mut self, a: &str, val: &str) -> Fallible<()> {
        let (cmd, arg) = a.split_once(':').unwrap_or((a, ""));
        let n = arg.parse::<usize>().unwrap_or(usize::MAX);
        let idx = val.parse::<usize>().unwrap_or(usize::MAX);
        match cmd {
            "net" => self.network_action(arg, val)?,
            "start" => {}
            "look" => {
                self.appearance();
                self.refresh()
            }
            "refresh" => self.refresh(),
            "audio" => self.refresh_audio(),
            "inputs" if self.page == "audio" => {
                self.inputs = if self.inputs.is_some() {
                    None
                } else {
                    Some(self.provider.inputs())
                };
            }
            "devices" => {
                if let Some(s) = &mut self.subscription {
                    let _ = s.refresh();
                }
                self.refresh()
            }
            "power" => {
                self.refresh();
                self.power_change(self.battery)?
            }
            "nav" if matches!(arg, "resources" | "about") => self.go(arg),
            "nav" if arg == "controls" => {
                self.go("controls");
                self.control_filter = 0;
                self.control_status = 0;
                self.refresh();
            }
            "controlFilter" => self.control_filter = idx,
            "controlStatus" if idx < 4 => self.control_status = idx,
            "nav" => {
                if let Some(e) = catalog::find(arg) {
                    if e.category == "network" {
                        self.net.tab = if matches!(e.kind, "link" | "direct") {
                            4
                        } else {
                            0
                        };
                    }
                    self.go(e.category);
                    self.focus = arg.into();
                    self.refresh();
                }
            }
            "back" => {
                if let Some(p) = self.back.pop() {
                    self.forward.push(std::mem::replace(&mut self.page, p))
                }
            }
            "forward" => {
                if let Some(p) = self.forward.pop() {
                    self.back.push(std::mem::replace(&mut self.page, p))
                }
            }
            "pins" => self.editing_pins = !self.editing_pins,
            "pin" => {
                if let Some(i) = self.pins.iter().position(|p| p == arg) {
                    self.pins.remove(i);
                } else if catalog::find(arg).is_some() {
                    self.pins.push(arg.into())
                }
                self.engine.put("pins", &json!(self.pins))?;
            }
            "up" => self.move_pin(n, n.saturating_sub(1))?,
            "down" => self.move_pin(n, n.saturating_add(1))?,
            "move" => self.move_pin(n, idx)?,
            "output" => {
                if let Some(o) = self.outputs.get(idx) {
                    self.target = o.id.clone();
                    self.refresh_audio()
                }
            }
            "set" => self.edit_value(arg, val)?,
            "propose" => {
                self.edit_value(arg, val)?;
                self.review = !self.draft.is_empty()
            }
            "mode" => self.edit_value("mouse.lines", if idx == 1 { "page" } else { "3" })?,
            "open" => {
                let suffix = catalog::find(arg)
                    .and_then(|e| e.suffix)
                    .ok_or("2: Unknown link")?;
                deck_windows::launch(suffix)?;
                self.notice = self.t(
                    "Windows accepted the request. You can also copy the path.",
                    "ویندوز درخواست را پذیرفت. می‌توانید مسیر را کپی کنید.",
                )
            }
            "review" => self.review = !self.draft.is_empty(),
            "closeReview" => {
                self.review = false;
                if self.draft.is_empty() {
                    self.discard()
                }
            }
            "discard" => self.discard(),
            "include" => {
                if val == "false" {
                    self.excluded.insert(n);
                } else {
                    self.excluded.remove(&n);
                }
            }
            "apply" => self.apply(val == "confirmed")?,
            "undo" => self.undo_plan(arg)?,
            "undoLast" => {
                if let Some(id) = self
                    .runs
                    .iter()
                    .find(|r| r.undo_of.is_none() && r.items.iter().any(|i| i.status == "verified"))
                    .map(|r| r.id.clone())
                {
                    self.undo_plan(&id)?
                }
            }
            "defaults" => match arg {
                "review" => {
                    let profile = self.defaults().cloned().ok_or_else(|| {
                        self.t(
                            "Select a saved profile first.",
                            "ابتدا پروفایل ذخیره‌شده را انتخاب کنید.",
                        )
                    })?;
                    let current = self.engine.profile_snapshot()?;
                    if current.default_name.as_ref() != Some(&profile.name)
                        || current.revisions.get(&profile.name)
                            != self.profile_revisions.get(&profile.name)
                    {
                        return Err(self.t(
                            "My defaults changed in another window. Review the refreshed selection.",
                            "پیش‌فرض‌های من در پنجرهٔ دیگری تغییر کرد. انتخاب تازه را بررسی کنید.",
                        ));
                    }
                    self.profile(profile)?;
                }
                "select" => {
                    let name = if idx == 0 {
                        None
                    } else {
                        Some(
                            self.profiles
                                .iter()
                                .filter(|p| !p.settings.is_empty())
                                .nth(idx - 1)
                                .ok_or("2: Missing profile")?
                                .name
                                .clone(),
                        )
                    };
                    self.set_defaults(name.as_deref())?;
                }
                _ => return Err("2: Unknown defaults command.".into()),
            },
            "reviewProfile" => {
                if let Some(p) = self.profiles.get(n).cloned() {
                    self.profile(p)?
                }
            }
            "template" => self.profile(self.template(n))?,
            "saveTemplate" => self.engine.save_profile(None, &self.template(n))?,
            "map" => {
                if let Some(t) = self.unmapped().get(n) {
                    self.maps.insert(
                        t.clone(),
                        self.outputs
                            .get(idx)
                            .map(|o| o.id.clone())
                            .unwrap_or_default(),
                    );
                }
            }
            "preview" => {
                if self.unmapped().iter().any(|k| !self.maps.contains_key(k)) {
                    return Err(self.t(
                        "Select an output or skip it.",
                        "یک خروجی انتخاب کنید یا کنار بگذارید.",
                    ));
                }
                self.preview()?
            }
            "merge" => self.merge(arg == "replace"),
            "cancel" => {
                self.mapping = None;
                self.conflicts.clear();
                self.pending.clear();
                self.suggestion = None;
            }
            "sort" => self.sort = idx == 1,
            "delete" => self.remove_profile(n)?,
            "import" => {
                self.engine.import_profile(Path::new(val))?;
                self.notice = self.t(
                    "Profile imported. No settings changed.",
                    "پروفایل وارد شد. تنظیمات تغییری نکرد.",
                )
            }
            "export" => {
                if let Some(p) = self.profiles.get(n) {
                    self.engine.export_profile(&p.name, Path::new(val), true)?;
                    self.notice = self.t("Profile exported.", "پروفایل صادر شد.")
                }
            }
            "ed" => self.editor(a, val)?,
            "hist" => self.history_action(a, val)?,
            "pref" => {
                let value = match arg {
                    "opening" => json!(OPENING_PAGES.get(idx).ok_or("2: Invalid start page")?),
                    "lang" => json!(["auto", "en", "fa"].get(idx)),
                    "theme" => json!(["auto", "light", "dark", "system"].get(idx)),
                    "material" => json!(["auto", "solid", "mica", "acrylic", "glass"].get(idx)),
                    "retention" => {
                        self.engine.set_retention(
                            *[10, 30, 100, 0].get(idx).ok_or("Invalid selection")?,
                        )?;
                        json!(idx)
                    }
                    "updates" | "accent" | "motion" | "compact" => json!(val == "true"),
                    _ => return Err("2: Unknown preference.".into()),
                };
                self.engine.put_preference(arg, &value)?;
                self.prefs[arg] = value;
                self.appearance();
                if arg == "lang" {
                    self.refresh()
                }
            }
            "reset" => {
                self.prefs = json!({});
                self.engine.put("preferences", &self.prefs)?;
                self.appearance();
                self.refresh()
            }
            "clearHistory" => {
                self.engine.clear_history()?;
                if self.undo.is_some() {
                    self.discard()
                }
            }
            "clearData" => {
                self.engine.clear_data()?;
                self.discard();
                self.prefs = json!({});
                self.pins = pins();
                self.edit = Editor::default();
                self.hist = History::default();
                self.suggestion = None;
                self.go("home");
                self.appearance();
                self.refresh()
            }
            _ => return Err(format!("Unknown action {cmd}")),
        }
        Ok(())
    }
    pub fn dispatch(&mut self, a: &str, val: &str, req: &Value) -> Fallible<Value> {
        if a == "search" {
            return Ok(self.search(val));
        }
        if !matches!(a, "look" | "refresh" | "audio" | "devices" | "power") {
            self.notice.clear();
        }
        self.focus.clear();
        let result = self.act(a, val);
        if self.page != "audio" {
            self.inputs = None;
        }
        if self.page == "network" && matches!(a, "back" | "forward") {
            self.net.reload();
        }
        if result.is_err() && a == "apply" {
            self.refresh()
        }
        let current = self.engine.profile_snapshot()?;
        if self.profile_revisions != current.revisions {
            self.suggestion = None;
        }
        self.profiles = current.profiles;
        self.profile_revisions = current.revisions;
        self.prefs["defaults"] = json!(current.default_name);
        self.runs = self.engine.history()?;
        self.disabled = self.engine.retention()? == 0;
        let mut view = self.view();
        if let Err(e) = result {
            view["error"] = json!(self.local_error(&e))
        }
        view["seq"] = req["seq"].clone();
        Ok(view)
    }
    pub fn local_error(&self, e: &str) -> String {
        if !self.fa || e.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c)) {
            return e.into();
        }
        let reason = match e.chars().next() {
            Some('3') if e.contains("No saved Windows preference") => {
                "ابتدا یک بار این گزینه را در ویندوز تنظیم کنید."
            }
            Some('3') if e.contains("touchpad") => "پد لمسی سازگار یا قابلیت لازم پیدا نشد.",
            Some('3') if e.contains("microphone") => "میکروفون پیش‌فرض فعال پیدا نشد.",
            Some('3') if e.contains("custom value") => {
                "ویندوز مقداری سفارشی گزارش می‌کند که از اینجا قابل بازگردانی نیست."
            }
            Some('2') => "ورودی نامعتبر است. نام، مقدار و قالب را بررسی کنید.",
            Some('3') => "دسترسی یا دستگاه لازم موجود نیست.",
            Some('4') => "وضعیت تغییر کرده یا تأیید لازم است. دوباره بررسی کنید.",
            Some('5') => "نتیجه تأیید نشد. تاریخچه را بررسی کنید.",
            _ => "عملیات کامل نشد. عیب‌یابی را بررسی کنید.",
        };
        format!("{reason}\n\u{2066}{e}\u{2069}")
    }
}

pub const OPENING_PAGES: &[&str] = &[
    "home",
    "controls",
    "profiles",
    "network",
    "resources",
    "system",
    "devices",
    "audio",
    "display",
    "personalization",
    "accessibility",
    "diagnostics",
];
fn opening_page(prefs: &Value, settings: bool) -> &'static str {
    if settings {
        return "preferences";
    }
    OPENING_PAGES
        .iter()
        .copied()
        .find(|p| prefs["opening"] == *p)
        .unwrap_or("home")
}
impl App {
    pub fn defaults(&self) -> Option<&Profile> {
        let name = self.prefs["defaults"].as_str()?;
        self.profiles
            .iter()
            .find(|p| p.name == name && !p.settings.is_empty())
    }
    pub fn set_defaults(&mut self, name: Option<&str>) -> Fallible<()> {
        let selected = match name {
            Some(name) => Some((
                name,
                self.profile_revisions
                    .get(name)
                    .ok_or("2: Missing profile.")?
                    .as_str(),
            )),
            None => None,
        };
        self.engine.select_default(selected)
    }
}
#[cfg(test)]
mod opening_tests {
    use super::*;
    #[test]
    fn opening_pages_are_local_and_settings_flag_wins() {
        assert_eq!(
            opening_page(&json!({"opening":"network"}), false),
            "network"
        );
        assert_eq!(
            opening_page(&json!({"opening":"network"}), true),
            "preferences"
        );
        for bad in [
            "apply",
            "ed:save",
            "delete:0",
            "open:gaming",
            "https://example.com",
            "",
        ] {
            assert_eq!(opening_page(&json!({"opening":bad}), false), "home");
        }
    }
}

#[cfg(test)]
mod capture_tests {
    #[test]
    fn refresh_reads_both_capture_controls_without_an_output() {
        let ids = super::capture_controls().collect::<Vec<_>>();
        assert!(ids.contains(&"microphone.volume"));
        assert!(ids.contains(&"microphone.mute"));
        assert!(ids.iter().all(|id| !id.starts_with("audio.")));
    }
}
