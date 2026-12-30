use crate::state::App;
use domain::{Caution, Profile, caution, display_value, needs_confirmation};
use serde_json::{Value, json};
use std::collections::BTreeSet;
pub fn btn(a: impl ToString, label: impl ToString) -> Value {
    json!({"a":a.to_string(),"label":label.to_string()})
}
pub fn icon(a: impl ToString, label: impl ToString, glyph: &str) -> Value {
    json!({"a":a.to_string(),"label":label.to_string(),"icon":glyph})
}
pub fn row(id: &str, title: impl ToString, sub: impl ToString, buttons: Vec<Value>) -> Value {
    json!({"id":id,"title":title.to_string(),"sub":sub.to_string(),"buttons":buttons})
}
pub fn group(title: impl ToString, rows: Vec<Value>) -> Value {
    json!({"title":title.to_string(),"rows":rows})
}
pub fn date(time: u64) -> String {
    chrono::DateTime::from_timestamp_millis(time as i64)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%Y-%m-%d   %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}
fn percentage(id: &str) -> bool {
    matches!(
        id,
        "audio.volume" | "microphone.volume" | "screen.brightness"
    )
}
fn choice(action: &str, label: &str, opts: Vec<String>, index: usize) -> Value {
    json!({"a":action,"type":"choice","label":label,"options":opts,"value":index})
}
fn toggle(action: &str, label: &str, value: bool) -> Value {
    json!({"a":action,"type":"switch","label":label,"value":value})
}
/// Direct settings of a category in the order of the domain table, which keeps related
/// controls together.
fn direct_in(category: &str) -> impl Iterator<Item = &'static catalog::Entry> {
    domain::settings::all()
        .filter_map(|spec| catalog::find(spec.id))
        .filter(move |e| e.category == category)
}
fn direct_categories() -> Vec<&'static str> {
    let mut sections = Vec::new();
    for e in catalog::entries().iter().filter(|e| e.kind == "direct") {
        if !sections.contains(&e.category) {
            sections.push(e.category);
        }
    }
    sections
}
pub fn glyph(id: &str) -> &'static str {
    match id {
        "home" => "\u{e80f}",
        "profiles" => "\u{e9e9}",
        "history" => "\u{e81c}",
        "automations" => "\u{e945}",
        "system" | "info.build" => "\u{e770}",
        "display" | "info.display" | "win.display" => "\u{e7f4}",
        "audio" | "audio.volume" => "\u{e767}",
        "audio.mute" => "\u{e74f}",
        "devices" | "mouse.lines" => "\u{e962}",
        "network" | "info.network" => "\u{e701}",
        "personalization" => "\u{e790}",
        "apps" => "\u{e71d}",
        "accounts" => "\u{e77b}",
        "language" => "\u{e774}",
        "gaming" => "\u{e7fc}",
        "accessibility" => "\u{e776}",
        "privacy" => "\u{ea18}",
        "updates" => "\u{e895}",
        "diagnostics" => "\u{e9d9}",
        "preferences" => "\u{e713}",
        "mouse.speed" => "\u{e7c9}",
        "mouse.locate" => "\u{e81d}",
        "mouse.chars" => "\u{e8ab}",
        "bluetooth" => "\u{e702}",
        "info.power" | "info.battery" => "\u{e83f}",
        "info.storage" => "\u{eda2}",
        s if s.starts_with("keyboard.") => "\u{e765}",
        _ => "\u{e8b7}",
    }
}
impl App {
    pub fn display(&self, id: &str, value: &Value) -> String {
        let v = display_value(id, value);
        if let Some(b) = v.as_bool() {
            return if b {
                self.t("On", "روشن")
            } else {
                self.t("Off", "خاموش")
            };
        }
        if percentage(id) {
            return format!("{v}%");
        }
        if let Some(label) = domain::choices(id)
            .zip(v.as_u64())
            .and_then(|(labels, n)| labels.get(n as usize))
        {
            return self.t(label.0, label.1);
        }
        if id == "mouse.lines" {
            return if v["mode"] == "page" {
                self.t("One page", "یک صفحه")
            } else {
                format!("{} {}", v["count"], self.t("lines", "خط"))
            };
        }
        v.to_string()
    }
    /// Names of a setting's choices. A position is also the stored value.
    pub(crate) fn options(&self, id: &str) -> Vec<String> {
        domain::choices(id)
            .unwrap_or_default()
            .iter()
            .map(|(en, fa)| self.t(en, fa))
            .collect()
    }
    fn pin(&self, id: &str) -> Value {
        if self.pins.iter().any(|x| x == id) {
            icon(
                format!("pin:{id}"),
                self.t("Unpin", "برداشتن سنجاق"),
                "\u{e77a}",
            )
        } else {
            icon(
                format!("pin:{id}"),
                self.t("Pin to Home", "سنجاق به خانه"),
                "\u{e718}",
            )
        }
    }
    pub(crate) fn item(&self, id: &str, home: bool) -> Value {
        let Some(e) = catalog::find(id) else {
            return row(
                id,
                id,
                self.t("Unavailable", "در دسترس نیست"),
                vec![self.pin(id)],
            );
        };
        let title = self.name(id);
        let mut sub = String::new();
        let mut controls = vec![];
        let mut pending = false;
        match e.kind {
            "direct" => {
                if let Some(o) = self.observed(id) {
                    let draft = self.draft.iter().find(|c| c.before.same_key(o));
                    pending = draft.is_some();
                    let value = draft
                        .map(|c| display_value(id, &c.value))
                        .unwrap_or_else(|| o.value.clone());
                    let now = self.display(id, &o.value);
                    let target = if id.starts_with("audio.") {
                        format!("{} · ", self.output_name(&o.target))
                    } else {
                        String::new()
                    };
                    sub = format!("{target}{} {now}", self.t("Current", "فعلی"));
                    if pending {
                        sub.push_str(&self.t("   ·   Draft", "   ·   پیش‌نویس"))
                    } else if id == "mouse.locate" {
                        sub = self.t(
                            "Press Ctrl to show the pointer location.",
                            "برای نمایش مکان نشانگر، Ctrl را فشار دهید.",
                        )
                    } else if id == "mouse.chars" {
                        sub = self.t("Characters per wheel step", "تعداد نویسه در هر حرکت چرخ")
                    }
                    let action = format!("set:{id}");
                    let numeric = |kind: &str, num: &Value, min: u32, max: u32| json!({"a":action,"label":title,"type":kind,"min":min,"max":max,"value":num,"unit":if percentage(id){"%"}else{""}});
                    match id {
                        "mouse.speed" => controls.push(numeric("slider", &value, 1, 20)),
                        _ if percentage(id) => controls.push(numeric("slider", &value, 0, 100)),
                        "keyboard.rate" => controls.push(numeric("slider", &value, 0, 31)),
                        "mouse.lines" => {
                            let page = value["mode"] == "page";
                            controls.push(choice(
                                "mode",
                                &title,
                                vec![self.t("Lines", "خط"), self.t("One page", "یک صفحه")],
                                usize::from(page),
                            ));
                            if !page {
                                controls.push(numeric("number", &value["count"], 0, 100))
                            }
                        }
                        "mouse.chars" => controls.push(numeric("number", &value, 0, 100)),
                        _ if domain::choices(id).is_some() => controls.push(choice(
                            &action,
                            &title,
                            self.options(id),
                            value.as_u64().unwrap_or_default() as usize,
                        )),
                        _ => match domain::numeric_bounds(id) {
                            Some((min, max)) => controls.push(numeric(
                                if max <= 32 { "slider" } else { "number" },
                                &value,
                                min,
                                max,
                            )),
                            None => controls.push(toggle(&action, &title, value == true)),
                        },
                    }
                } else {
                    sub = self
                        .obs
                        .get(id)
                        .and_then(|r| r.as_ref().err())
                        .map(|e| self.local_error(e))
                        .unwrap_or(self.t("Unavailable", "در دسترس نیست"));
                    controls.push(btn("refresh", self.t("Retry", "تلاش مجدد")))
                }
            }
            "info" => {
                if let Some(r) = self.info.get(id.trim_start_matches("info.")) {
                    match r {
                        Ok(v) => {
                            sub = v.clone();
                            controls.push(
                                json!({"label":self.t("Copy","کپی"),"copy":v,"icon":"\u{e8c8}"}),
                            )
                        }
                        Err(e) => {
                            sub = self.local_error(e);
                            controls.push(btn("refresh", self.t("Retry", "تلاش مجدد")))
                        }
                    }
                }
            }
            "link" | "manual" => {
                let path = e.path(self.fa);
                sub = if e.kind == "manual" {
                    path.clone()
                } else if id == "defaultapps" {
                    self.t(
                        "Choose your browser in Windows Settings.",
                        "انتخاب مرورگر در تنظیمات ویندوز انجام می‌شود.",
                    )
                } else {
                    e.requirement(self.fa).to_string()
                };
                if e.suffix.is_some() {
                    controls.push(
                        json!({"a":format!("open:{id}"),"label":e.method(self.fa),"external":true}),
                    )
                }
                if !home {
                    controls.push(json!({"label":self.t("Copy path","کپی مسیر"),"copy":path,"icon":if e.kind=="link"{"\u{e8c8}"}else{""}}))
                }
            }
            _ => controls.push(btn(
                format!("nav:{id}"),
                self.t("View settings", "نمایش تنظیمات"),
            )),
        }
        let mut r = row(id, title, sub, controls);
        r["icon"] = json!(if glyph(id) == "\u{e8b7}" {
            glyph(e.category)
        } else {
            glyph(id)
        });
        r["pending"] = json!(pending);
        if !home {
            r["pin"] = self.pin(id)
        } else if self.editing_pins
            && let Some(i) = self.pins.iter().position(|p| p == id)
        {
            let mut items = vec![];
            if i > 0 {
                items.push(icon(
                    format!("up:{i}"),
                    self.t("Move up", "بالا"),
                    "\u{e74a}",
                ))
            }
            if i + 1 < self.pins.len() {
                items.push(icon(
                    format!("down:{i}"),
                    self.t("Move down", "پایین"),
                    "\u{e74b}",
                ))
            }
            items.push(self.pin(id));
            r["buttons"] = json!(items);
            r["drag"] = json!(i)
        }
        r
    }
    // Generate the complete editor from the same registry used by profiles and search.
    fn controls_page(&self) -> Vec<Value> {
        let sections = direct_categories();
        let mut labels = vec![self.t("All categories", "همهٔ دسته‌ها")];
        labels.extend(sections.iter().map(|cat| self.name(cat)));
        let index = if self.control_filter < labels.len() {
            self.control_filter
        } else {
            0
        };
        let filter = self.t("Category", "دسته‌بندی");
        let included = |e: &catalog::Entry| index == 0 || sections[index - 1] == e.category;
        let total = domain::settings::all()
            .filter_map(|s| catalog::find(s.id))
            .filter(|e| included(e))
            .count();
        let available = domain::settings::all()
            .filter_map(|s| catalog::find(s.id))
            .filter(|e| included(e) && self.observed(e.id).is_some())
            .count();
        let status = self.t("Show", "نمایش");
        let mut groups = vec![group(
            "",
            vec![
                row(
                    "filter",
                    &filter,
                    self.t(
                        "Changes stay in your draft until you apply them.",
                        "تغییرها تا زمان اعمال در پیش‌نویس می‌مانند.",
                    ),
                    vec![choice("controlFilter", &filter, labels, index)],
                ),
                row(
                    "control-status",
                    &status,
                    self.t(
                        &format!("{available} of {total} available on this PC"),
                        &format!("{available} از {total} مورد در این دستگاه در دسترس است"),
                    ),
                    vec![choice(
                        "controlStatus",
                        &status,
                        vec![
                            self.t("All", "همه"),
                            self.t("Available", "در دسترس"),
                            self.t("Unavailable", "خارج از دسترس"),
                            self.t("In draft", "در پیش‌نویس"),
                        ],
                        self.control_status,
                    )],
                ),
            ],
        )];
        for (i, cat) in sections.into_iter().enumerate() {
            if index != 0 && i + 1 != index {
                continue;
            }
            let mut rows = Vec::new();
            let items = direct_in(cat)
                .filter(|e| match self.control_status {
                    1 => self.observed(e.id).is_some(),
                    2 => self.observed(e.id).is_none(),
                    3 => self
                        .observed(e.id)
                        .is_some_and(|o| self.draft.iter().any(|d| d.before.same_key(o))),
                    _ => true,
                })
                .collect::<Vec<_>>();
            if items.is_empty() {
                continue;
            }
            if cat == "audio" {
                rows.push(self.output_selector());
            }
            rows.extend(items.into_iter().map(|e| self.item(e.id, false)));
            groups.push(group(self.name(cat), rows));
        }
        if groups.len() == 1 {
            groups.push(group(
                "",
                vec![row(
                    "controls-empty",
                    self.t("No matching controls", "موردی پیدا نشد"),
                    self.t(
                        "Try another category or filter.",
                        "دسته یا فیلتر دیگری را انتخاب کنید.",
                    ),
                    vec![btn(
                        "nav:controls",
                        self.t("Clear filters", "پاک کردن فیلترها"),
                    )],
                )],
            ));
        }
        groups
    }
    fn output_selector(&self) -> Value {
        let label = self.t("Control output", "هدف کنترل صدا");
        let mut names: Vec<_> = self
            .outputs
            .iter()
            .map(|o| self.output_name(&o.id))
            .collect();
        let index = self
            .outputs
            .iter()
            .position(|o| o.id == self.target)
            .unwrap_or_else(|| {
                names.push(self.output_name(&self.target));
                names.len() - 1
            });
        row(
            "output",
            &label,
            self.t(
                "Only controls the selected device. The Windows default stays the same.",
                "فقط دستگاه انتخابی کنترل می‌شود. پیش‌فرض ویندوز تغییر نمی‌کند.",
            ),
            vec![choice("output", &label, names, index)],
        )
    }
    fn input_group(&self) -> Value {
        let toggle = if self.inputs.is_some() {
            self.t("Hide", "پنهان کردن")
        } else {
            self.t("Show inputs", "نمایش ورودی‌ها")
        };
        let mut rows = vec![row(
            "inputs",
            self.t("Recording devices", "دستگاه‌های ورودی"),
            self.t(
                "Only the default input can be adjusted. No audio is recorded.",
                "فقط ورودی پیش‌فرض قابل تنظیم است. صدا ضبط نمی‌شود.",
            ),
            vec![btn("inputs", toggle)],
        )];
        let unknown = self.t("Unknown", "نامشخص");
        match &self.inputs {
            Some(Ok(inputs)) if inputs.is_empty() => rows.push(row(
                "inputs-empty",
                self.t("No active input", "ورودی فعالی وجود ندارد"),
                "",
                vec![],
            )),
            Some(Ok(inputs)) => {
                for (index, input) in inputs.iter().enumerate() {
                    let mut details = vec![];
                    if input.device.default {
                        details.push(self.t("Default", "پیش‌فرض"));
                    }
                    if input.calls {
                        details.push(self.t("Calls", "تماس‌ها"));
                    }
                    let volume = input
                        .volume
                        .map(|v| format!("{v}%"))
                        .unwrap_or_else(|| unknown.clone());
                    let mute = match input.mute {
                        Some(true) => self.t("Muted", "بی‌صدا"),
                        Some(false) => self.t("Unmuted", "صدا فعال"),
                        None => self.t("Mute status unknown", "وضعیت صدا نامشخص"),
                    };
                    details.push(volume);
                    details.push(mute);
                    rows.push(row(
                        &format!("input-{index}"),
                        &input.device.name,
                        details.join(" · "),
                        vec![],
                    ));
                }
            }
            Some(Err(e)) => rows.push(row(
                "inputs-error",
                self.t("Cannot list inputs", "نمایش ورودی‌ها ممکن نیست"),
                self.local_error(e),
                vec![btn("refresh", self.t("Retry", "تلاش دوباره"))],
            )),
            None => {}
        }
        group(self.t("Input devices", "دستگاه‌های ورودی"), rows)
    }
    fn category(&self) -> Vec<Value> {
        let mut groups = Vec::new();
        if self.page == "audio" {
            groups.push(group(
                self.t("Output", "خروجی"),
                vec![
                    self.output_selector(),
                    self.item("audio.volume", false),
                    self.item("audio.mute", false),
                ],
            ));
        }
        // One group for each area of the category, named by the end of its path.
        let mut areas: Vec<(&str, &str, Vec<Value>)> = Vec::new();
        for entry in direct_in(&self.page).filter(|e| !e.id.starts_with("audio.")) {
            let row = self.item(entry.id, false);
            match areas.iter_mut().find(|area| area.0 == entry.route) {
                Some(area) => area.2.push(row),
                None => areas.push((entry.route, entry.id, vec![row])),
            }
        }
        for (route, first, mut rows) in areas {
            if route == "devices/keyboard" {
                rows.push(row(
                    "typing",
                    self.t("Test key repeat", "آزمون تکرار کلید"),
                    self.t(
                        "Hold a key here. This text is never saved.",
                        "یک کلید نگه دارید. متن ذخیره نمی‌شود.",
                    ),
                    vec![json!({"type":"test","label":self.t("Typing test","آزمون تایپ")})],
                ));
            }
            let path = catalog::find(first)
                .map(|e| e.path(self.fa))
                .unwrap_or_default();
            let area = path.rsplit(" / ").next().unwrap_or_default();
            groups.push(group(area, rows));
        }
        if self.page == "audio" {
            groups.push(self.input_group());
        }
        for kind in ["info", "link", "manual"] {
            let rows: Vec<_> = catalog::entries()
                .iter()
                .filter(|e| {
                    e.category == self.page
                        && e.kind == kind
                        && (self.focus == e.id
                            || match e.hardware {
                                "battery" => self.battery.is_some(),
                                "output" => !self.outputs.is_empty(),
                                _ => true,
                            })
                })
                .map(|e| self.item(e.id, false))
                .collect();
            if !rows.is_empty() {
                groups.push(group(
                    match kind {
                        "info" => self.t("Current status", "وضعیت فعلی"),
                        "manual" => self.t("Control Panel", "کنترل پنل"),
                        _ => self.t("Related settings", "تنظیمات مرتبط"),
                    },
                    rows,
                ))
            }
        }
        groups
    }
    fn profiles_view(&self, home: bool) -> Vec<Value> {
        let mut g = vec![];
        let review = self.t("Review", "مرور");
        let defaults = self.defaults();
        let mut tools = vec![];
        if !home {
            let mut labels = vec![self.t("No default", "بدون پیش‌فرض")];
            labels.extend(
                self.profiles
                    .iter()
                    .filter(|p| !p.settings.is_empty())
                    .map(|p| p.name.clone()),
            );
            let index = defaults
                .and_then(|p| labels.iter().skip(1).position(|n| n == &p.name))
                .map_or(0, |i| i + 1);
            if labels.len() > 1 {
                tools.push(choice(
                    "defaults:select",
                    &self.t("My defaults", "پیش‌فرض‌های من"),
                    labels,
                    index,
                ));
            } else {
                tools.push(btn(
                    "ed:capture",
                    self.t("Capture current settings", "ثبت تنظیمات فعلی"),
                ));
            }
        }
        if defaults.is_some() {
            tools.push(btn("defaults:review", &review))
        }
        if !tools.is_empty() {
            let text = defaults
                .map(|p| {
                    format!(
                        "{}  ·  {}",
                        p.name,
                        self.t("Review before applying", "مرور پیش از اعمال")
                    )
                })
                .unwrap_or_else(|| {
                    self.t(
                        "Pick a saved profile to review from Home. It never runs automatically.",
                        "یک پروفایل را برای مرور از خانه انتخاب کنید. خودکار اجرا نمی‌شود.",
                    )
                });
            g.push(group(
                "",
                vec![row(
                    "my-defaults",
                    self.t("My defaults", "پیش‌فرض‌های من"),
                    text,
                    tools,
                )],
            ));
        }
        let last = |p: &Profile| {
            self.runs
                .iter()
                .find(|r| r.profile.as_ref() == Some(&p.name))
                .map(|r| r.time)
                .unwrap_or_default()
        };
        let mut sorted: Vec<_> = self.profiles.iter().enumerate().collect();
        if self.sort {
            sorted.sort_by_key(|(_, p)| std::cmp::Reverse(last(p)))
        } else {
            sorted.sort_by_key(|(_, p)| p.name.to_lowercase())
        }
        if !home {
            g.push(group(
                "",
                vec![row(
                    "sort",
                    self.t("Sort profiles", "مرتب‌سازی"),
                    "",
                    vec![choice(
                        "sort",
                        &self.t("Sort", "مرتب‌سازی"),
                        vec![self.t("Name", "نام"), self.t("Last used", "آخرین استفاده")],
                        usize::from(self.sort),
                    )],
                )],
            ))
        }
        let rows:Vec<_>=sorted.into_iter().map(|(i,p)|{
 let mut details=format!("{} {}",p.settings.len(),self.t(if p.settings.len()==1{"setting"}else{"settings"},"تنظیم"));
 if !home{
 let mut known=true;let mut matched=true;
 for setting in &p.settings{
 if let Some(ob)=self.observed(&setting.id).filter(|o|o.target==setting.target){matched&=ob.value==setting.value}else{known=false}
 }
 if last(p)>0{let state=if !known{self.t("Unavailable","نامشخص")}else if matched{self.t("Matches","مطابق")}else{self.t("Partly changed","بخشی تغییر کرده")};details+=&format!(" · {} · {}",date(last(p)),state)}
 for t in p.settings.iter().map(|s|&s.target).filter(|s|s.as_str()!="user").collect::<std::collections::BTreeSet<_>>(){details+=&format!(" · {}",self.output_name(t))}
 }
 let mut buttons=vec![];
 if !p.settings.is_empty(){buttons.push(btn(format!("reviewProfile:{i}"),&review))}
 if !home{
 buttons.push(icon(format!("ed:edit:{i}"),self.t("Edit","ویرایش"),"\u{e70f}"));
 buttons.push(icon(format!("ed:duplicate:{i}"),self.t("Duplicate","نسخه‌برداری"),"\u{e8c8}"));
 buttons.push(json!({"a":format!("export:{i}"),"label":self.t("Export JSON","خروجی JSON"),"file":"save","icon":"\u{e74e}"}));
 buttons.push(json!({"a":format!("delete:{i}"),"label":self.t("Delete","حذف"),"confirm":format!("{}  {}?",self.t("Delete profile","حذف پروفایل"),p.name),"icon":"\u{e74d}"}));
 }
 row(&format!("profile{i}"),&p.name,details,buttons)
 }).collect();
        if !rows.is_empty() {
            g.push(group(self.t("Profiles", "پروفایل‌ها"), rows))
        }
        let templates: Vec<_> = (0..3)
            .filter_map(|i| {
                let p = self.template(i);
                if self.profiles.iter().any(|x| x.name == p.name) {
                    return None;
                }
                let mut b = vec![];
                if i != 2 {
                    b.push(btn(format!("template:{i}"), &review))
                }
                if !home || i == 2 {
                    b.push(btn(
                        if i == 2 {
                            "ed:capture".into()
                        } else {
                            format!("saveTemplate:{i}")
                        },
                        if i == 2 {
                            self.t("Capture", "برداشت")
                        } else {
                            self.t("Save", "ذخیره")
                        },
                    ))
                }
                let mut r = row(
                    &format!("template{i}"),
                    p.name,
                    match i {
                        0 => self.t(
                            "Volume 32%  ·  Pointer speed 7  ·  Scroll 2 lines",
                            "صدا ۳۲٪  ·  سرعت ۷  ·  پیمایش ۲ خط",
                        ),
                        1 => self.t("Mute output  ·  Scroll 6 lines", "قطع صدا  ·  پیمایش ۶ خط"),
                        _ => self.t(
                            "Create a profile from current settings.",
                            "ساخت پروفایل از وضعیت فعلی",
                        ),
                    },
                    b,
                );
                r["icon"] = json!(["\u{e7f4}", "\u{e74f}", "\u{e821}"][i]);
                Some(r)
            })
            .collect();
        if !templates.is_empty() {
            g.push(group(
                self.t("Profile templates", "الگوهای پروفایل"),
                templates,
            ))
        }
        g
    }
    fn preferences(&self) -> Vec<Value> {
        let p = &self.prefs;
        let opt = |id: &str, title: String, sub: String, keys: &[&str], names: Vec<String>| {
            row(
                id,
                &title,
                sub,
                vec![choice(
                    &format!("pref:{id}"),
                    &title,
                    names,
                    keys.iter().position(|k| p[id] == *k).unwrap_or(0),
                )],
            )
        };
        let sw = |id: &str, title: String| {
            row(
                id,
                &title,
                "",
                vec![toggle(&format!("pref:{id}"), &title, p[id] == true)],
            )
        };
        let auto = self.t("Automatic", "خودکار");
        let pages = crate::state::OPENING_PAGES;
        let pages_localized = pages
            .iter()
            .map(|id| match *id {
                "resources" => self.t("Performance", "کارایی"),
                "controls" => self.t("All controls", "همهٔ کنترل‌ها"),
                _ => self.name(id),
            })
            .collect();
        vec![group(self.t("Startup","راه‌اندازی"),vec![
            opt("opening",self.t("Open RustDeck on","صفحهٔ شروع"),self.t("Choose your start page. Win+I still opens Windows Settings.","صفحهٔ اول را انتخاب کنید. کلید Win+I تنظیمات ویندوز را باز می‌کند."),pages,pages_localized)
        ]),group(self.t("Appearance","ظاهر"),vec![
 opt("theme",self.t("Theme","پوسته"),self.t("Automatic follows RustyFiles or Windows.","خودکار از RustyFiles یا ویندوز پیروی می‌کند."),&["auto","light","dark","system"],vec![auto.clone(),self.t("Light","روشن"),self.t("Dark","تیره"),self.t("Windows","ویندوز")]),
 opt("material",self.t("Window material","جنس پنجره"),self.t("Liquid glass processes the desktop locally on the GPU. Windows may exclude this window from recordings.","شیشه مایع تصویر دسکتاپ را به‌صورت محلی پردازش می‌کند. ممکن است پنجره در ضبط صفحه دیده نشود."),&["auto","solid","mica","acrylic","glass"],vec![auto.clone(),self.t("Solid","مات"),"Mica".into(),"Acrylic".into(),self.t("Liquid glass","شیشه مایع")]),
 opt("lang",self.t("Language","زبان"),String::new(),&["auto","en","fa"],vec![auto,"English".into(),"فارسی".into()]),
 sw("accent",self.t("Use Windows accent","رنگ تأکیدی ویندوز")),sw("compact",self.t("Compact rows","ردیف فشرده")),sw("motion",self.t("Reduce motion","کاهش حرکت"))]),
 group(self.t("Privacy & storage","حریم خصوصی و ذخیره‌سازی"),vec![
 row("retention",self.t("Keep recent runs","تعداد اجراهای اخیر"),self.t("Off keeps undo in memory only until exit. No crash recovery.","در حالت خاموش بازگشت فقط تا خروج و بدون بازیابی پایدار است."),vec![choice("pref:retention",&self.name("history"),vec!["10".into(),"30".into(),"100".into(),self.t("Off","خاموش")],[10,30,100,0].iter().position(|n|Some(*n)==self.engine.retention().ok()).unwrap_or(1))]),
 row("reset",self.t("Reset preferences","بازنشانی ترجیحات"),self.t("Profiles and Windows settings stay unchanged.","پروفایل‌ها و تنظیمات ویندوز تغییر نمی‌کنند."),vec![btn("reset",self.t("Reset","بازنشانی"))]),
 row("clear",self.t("Delete local data","پاک‌کردن داده‌های محلی"),self.t("Removes profiles, rules, pins, preferences and history.","پروفایل‌ها، قوانین، سنجاق‌ها، ترجیحات و تاریخچه حذف می‌شوند."),vec![json!({"a":"clearData","label":self.t("Delete","حذف"),"confirm":self.t("Permanently delete all RustDeck local data? Windows settings will remain unchanged.","همه داده‌های محلی برنامه حذف شوند؟ تنظیمات ویندوز تغییر نمی‌کنند.")})])]),
 group(self.t("Keyboard shortcuts","میانبرها"),vec![row("keys",self.t("Navigation & review","پیمایش و مرور"),self.t("Ctrl+K  Search   ·   Ctrl+Shift+P  Commands   ·   Ctrl+B  Sidebar\nAlt+← / →  Back / forward   ·   F6  Next region   ·   F5  Refresh\nCtrl+Enter  Review   ·   Ctrl+Z  Preview undo   ·   Shift+F10  Menu","Ctrl+K جستجو   ·   Ctrl+Shift+P فرمان‌ها   ·   Ctrl+B ستون کناری\nAlt+← / → عقب و جلو   ·   F6 بخش بعدی   ·   F5 تازه‌خوانی\nCtrl+Enter مرور   ·   Ctrl+Z بازگشت   ·   Shift+F10 منو"),vec![])]),
 group(self.t("About","درباره"),vec![row("about",concat!("RustDeck Systems   ", env!("CARGO_PKG_VERSION")),"Behrad Ghasemi  ·  ParsaESC  ·  Danyal",vec![btn("nav:about",self.t("About","درباره")),btn("licenses",self.t("Licenses","مجوزها"))])])]
    }
    fn update_row(&self) -> Value {
        let title = self.t("Updates", "به‌روزرسانی");
        if ui::look::path().is_some()
            || !std::env::current_exe()
                .ok()
                .is_some_and(|p| p.with_file_name("rustdeck.com").is_file())
        {
            return row(
                "updates",
                title,
                self.t(
                    "RustyFiles installs new versions of this add-on.",
                    "نسخه‌های جدید این افزونه را RustyFiles نصب می‌کند.",
                ),
                vec![],
            );
        }
        let label = self.t("Check automatically", "بررسی خودکار");
        row(
            "updates",
            title,
            self.t(
                "Automatic checks ask GitHub at start and once a day while RustDeck is open. GitHub can see your public IP. You choose when to install.",
                "بررسی خودکار هنگام شروع و روزی یک بار تا زمانی که برنامه باز است از گیت‌هاب انجام می‌شود. گیت‌هاب نشانی IP عمومی شما را می‌بیند. زمان نصب با شماست.",
            ),
            vec![
                btn("update:check", self.t("Check now", "بررسی")),
                toggle("pref:updates", &label, self.prefs["updates"] == true),
            ],
        )
    }
    fn about_page(&self) -> Vec<Value> {
        let version = concat!("RustDeck Systems ", env!("CARGO_PKG_VERSION"));
        let repo = "https://github.com/justbehrad/rustdeck-systems";
        let copy = |text: &str| json!({"label":self.t("Copy","کپی"),"copy":text,"icon":"\u{e8c8}"});
        vec![
            group(self.t("Application","برنامه"),vec![
                row("version",version,self.t("Windows 11 x64  ·  MIT license","ویندوز ۱۱، ۶۴ بیتی  ·  مجوز MIT"),vec![copy(version),btn("licenses",self.t("Licenses","مجوزها"))]),
                self.update_row(),
                row("credits",self.t("Credits","سازندگان"),"Behrad Ghasemi\nParsaESC\nDanyal",vec![]),
            ]),
            group(self.t("Open source","متن‌باز"),vec![
                row("source",self.t("Project on GitHub","پروژه در گیت‌هاب"),repo,vec![copy(repo)]),
                row("contribute",self.t("Contributing","مشارکت در توسعه"),self.t("Start with CONTRIBUTING.md. Coding agents can use AGENTS.md to find the code and tests.","برای شروع CONTRIBUTING.md را بخوانید. راهنمای یافتن کد و آزمون‌ها برای عامل‌ها در AGENTS.md است."),vec![copy(&format!("{repo}/blob/main/AGENTS.md"))]),
            ]),
            group(self.t("Local data","داده‌های محلی"),vec![row("data-location",self.t("Profiles, history and preferences","پروفایل‌ها، تاریخچه و ترجیحات"),r"%LOCALAPPDATA%\ControlSurface\v1",vec![btn("nav:preferences",self.name("preferences"))])])
        ]
    }
}

impl App {
    pub fn search(&self, q: &str) -> Value {
        let mut items = Vec::new();
        self.net_search(q, &mut items);
        let query = catalog::normalize(q.trim_start_matches('>'));
        if !query.is_empty()
            && catalog::normalize("my defaults default profile پیش‌فرض‌های من پروفایل پیش‌فرض")
                .contains(&query)
        {
            items.push(json!({"label":self.t("My defaults","پیش‌فرض‌های من"),"a":"nav:profiles","icon":"\u{e9e9}","group":self.name("profiles")}));
        }
        for (page, label, terms, symbol) in [
            (
                "resources",
                self.t("Performance", "کارایی"),
                "performance resources memory cpu ram uptime monitor پردازنده حافظه منابع کارایی پایش",
                "\u{e9d9}",
            ),
            (
                "about",
                self.t("About RustDeck", "دربارهٔ برنامه"),
                "about version update upgrade credits behrad ghasemi parsaesc danyal contributors github به‌روزرسانی آپدیت درباره نسخه سازندگان به‌راد بهراد پارسا دانیال",
                "\u{e946}",
            ),
        ] {
            if query.is_empty() || catalog::normalize(terms).contains(&query) {
                items.push(json!({"label":label,"a":format!("nav:{page}"),"icon":symbol,"group":self.t("Commands","فرمان‌ها")}));
            }
        }
        if query.is_empty() || catalog::normalize("all controls direct settings edit here همهٔ کنترل‌ها تنظیمات مستقیم ویرایش در برنامه").contains(&query) {
            items.push(json!({"label":self.t("All controls","همهٔ کنترل‌ها"),"a":"nav:controls","icon":"\u{e9e9}","group":self.t("Commands","فرمان‌ها")}));
        }
        if q.is_empty() || q.starts_with('>') {
            for (a, label, g) in [
                (
                    "ed:capture",
                    self.t(
                        "Create profile from current settings",
                        "ساخت پروفایل از وضعیت فعلی",
                    ),
                    "\u{e710}",
                ),
                (
                    "review",
                    self.t("Review changes", "مرور تغییرات"),
                    "\u{e73a}",
                ),
                (
                    "nav:history",
                    self.t("Open history", "باز کردن تاریخچه"),
                    glyph("history"),
                ),
            ] {
                let query = catalog::normalize(q);
                if catalog::normalize(&label).contains(&query)
                    || catalog::normalize(a).contains(&query)
                {
                    items.push(
                        json!({"label":label,"a":a,"icon":g,"group":self.t("Commands","فرمان‌ها")}),
                    )
                }
            }
        }
        let mut add = |id: &str, reason: String, value: Option<u32>| {
            if let Some(e) = catalog::find(id) {
                let mut sub = format!("{}   ·   {}", e.path(self.fa), e.method(self.fa));
                if let Some(o) = self.observed(id) {
                    sub += &format!("   ·   {}", self.display(id, &o.value))
                }
                if !reason.is_empty() {
                    sub += &format!("   ·   {reason}")
                }
                let mut hit = json!({"label":e.title(self.fa),"a":format!("nav:{id}"),"icon":glyph(if glyph(id)=="\u{e8b7}"{e.category}else{id}),"group":if q.is_empty(){self.t("Pinned","سنجاق‌ها")}else{self.name(e.category)},"sub":sub,"pin":self.pin(id)});
                if let Some(n) = value
                    && let Some(o) = self.observed(id)
                {
                    hit["a"] = json!(format!("propose:{id}"));
                    hit["v"] = json!(n.to_string());
                    let prompt = format!(
                        "{}   ·   {}   ·   {}%",
                        self.name(id),
                        self.output_name(&o.target),
                        n
                    );
                    hit["label"] = json!(prompt);
                    hit["confirm"] = json!(format!(
                        "{}\n{prompt}",
                        self.t("Add to draft?", "به پیش‌نویس افزوده شود؟")
                    ));
                }
                items.push(hit);
            }
        };
        if q.is_empty() {
            for id in &self.pins {
                add(id, String::new(), None)
            }
        } else if !q.starts_with('>') {
            for h in catalog::search(q) {
                add(h.entry.id, h.reason(self.fa), h.value)
            }
        }
        json!({"hits":items,"query":q})
    }
    fn caution_text(&self, reason: Caution) -> String {
        match reason {
            Caution::Microphone => self.t("Unmuting can expose sound to apps with microphone access.","با روشن شدن میکروفون، برنامه‌های مجاز ممکن است صدا را دریافت کنند."),
            Caution::Proxy => self.t("Changing proxy settings can interrupt access or route traffic through a server or setup script.","تغییر تنظیمات پروکسی ممکن است اتصال را قطع کند یا مسیر ترافیک را با سرور یا اسکریپت تغییر دهد."),
            Caution::Input => self.t(
                "Typing, clicking or pointing will respond differently, also in RustDeck. Filter keys ignores short key presses.",
                "پاسخ صفحه‌کلید، کلیک یا نشانگر، در این برنامه هم، تغییر می‌کند. فیلتر کلیدها فشردن‌های کوتاه را نادیده می‌گیرد.",
            ),
            Caution::Connection => self.t(
                "Wireless devices or the network can disconnect. Keep another way to control this computer.",
                "ممکن است دستگاه‌های بی‌سیم یا شبکه قطع شوند. راه دیگری برای کنترل رایانه داشته باشید.",
            ),
            Caution::Protection => self.t(
                "This makes your account less protected.",
                "این کار حفاظت حساب شما را کمتر می‌کند.",
            ),
        }
    }
    fn review_panel(&self) -> Value {
        let mut diffs = vec![];
        for (i, c) in self.draft.iter().enumerate() {
            let b = &c.before;
            let conflict = self
                .observed(&b.id)
                .is_some_and(|o| o.same_key(b) && !o.unchanged(b));
            let mut sub = if b.id.starts_with("microphone.") {
                self.t("Default microphone", "میکروفون پیش‌فرض")
            } else if b.id == "screen.brightness" {
                self.t("Main display", "نمایشگر اصلی")
            } else if b.target == "user" {
                String::new()
            } else {
                self.output_name(&b.target)
            };
            if conflict {
                sub += &self.t("  Changed outside RustDeck", "  تغییر بیرونی")
            }
            let title = self.name(&b.id);
            diffs.push(json!({"title":title,"sub":sub,"old":self.display(&b.id,&b.value),"new":self.display(&b.id,&c.value),"risk":needs_confirmation(c)||conflict,
 "check":{"type":"check","a":format!("include:{i}"),"label":title,"value":!self.excluded.contains(&i)}}))
        }
        let selected = self.selected();
        let mut warnings = self.skipped.clone();
        if self.disabled {
            warnings.push(self.t(
                "History is off. Undo lasts only until exit.",
                "تاریخچه خاموش است. بازگشت تا خروج از برنامه ممکن است.",
            ))
        }
        let risk = selected.iter().any(needs_confirmation);
        let mut apply = btn(
            "apply",
            if self.undo.is_some() {
                self.t("Restore", "بازگشت")
            } else {
                self.t("Apply", "اعمال")
            } + &format!("  ({})", selected.len()),
        );
        apply["primary"] = json!(true);
        apply["disabled"] = json!(selected.is_empty());
        if risk {
            let mut texts = Vec::new();
            if selected
                .iter()
                .any(|c| needs_confirmation(c) && caution(c).is_none())
            {
                texts.push(self.t(
                    "This will raise volume or unmute an output.",
                    "صدا بلندتر یا از حالت سکوت خارج می‌شود.",
                ))
            }
            let reasons: BTreeSet<_> = selected.iter().filter_map(caution).collect();
            texts.extend(reasons.into_iter().map(|reason| self.caution_text(reason)));
            texts.push(self.t("Continue?", "ادامه می‌دهید؟"));
            warnings.extend(texts.iter().cloned());
            apply["confirm"] = json!(texts.join("\n"))
        }
        json!({"items":diffs,"apply":apply,"warnings":warnings,"name":self.source.clone().unwrap_or_else(||if self.undo.is_some(){self.t("Selective undo","بازگشت انتخابی")}else{self.t("Manual changes","تغییرات دستی")})})
    }
    pub fn view(&self) -> Value {
        let mut actions = vec![];
        let mut title = self.name(&self.page);
        let mut groups = match self.page.as_str() {
            "resources" => {
                title = self.t("Performance", "کارایی");
                vec![json!({"special":"resources"})]
            }
            "about" => {
                title = self.t("About RustDeck", "دربارهٔ برنامه");
                self.about_page()
            }
            "compare" => {
                title = self.t("Compare profiles", "مقایسهٔ پروفایل‌ها");
                actions.push(btn("nav:profiles", self.name("profiles")));
                self.compare_page()
            }
            "controls" => {
                title = self.t("All controls", "همهٔ کنترل‌ها");
                actions.push(btn("refresh", self.t("Refresh", "تازه‌خوانی")));
                self.controls_page()
            }
            "home" => {
                if !self.editing_pins {
                    actions.push(btn("nav:resources", self.t("Performance", "کارایی")));
                    actions.push(json!({"a":"nav:controls","label":self.t("All controls","همهٔ کنترل‌ها"),"primary":true}));
                }
                actions.push(btn(
                    "pins",
                    if self.editing_pins {
                        self.t("Done", "انجام شد")
                    } else {
                        self.t("Edit pins", "ویرایش سنجاق‌ها")
                    },
                ));
                if self.editing_pins {
                    actions.push(btn("search", self.t("Add", "افزودن")))
                }
                let mut rows: Vec<_> = self.pins.iter().map(|id| self.item(id, true)).collect();
                if rows.is_empty() {
                    rows.push(row(
                        "blank",
                        self.t("No pins yet", "هنوز سنجاقی نیست"),
                        "",
                        vec![btn("search", self.t("Find settings", "یافتن تنظیمات"))],
                    ))
                }
                let mut g = vec![group(self.t("Quick access", "دسترسی سریع"), rows)];
                g.extend(self.profiles_view(true));
                if let Some(r) = self.runs.iter().find(|r| r.status == "verified") {
                    g.push(group(
                        self.t("Last verified run", "آخرین اجرای تأییدشده"),
                        vec![row(
                            "last",
                            r.profile
                                .clone()
                                .unwrap_or_else(|| self.t("Settings", "تنظیمات")),
                            date(r.time),
                            vec![btn(format!("hist:run:{}", r.id), self.name("history"))],
                        )],
                    ))
                }
                g
            }
            "profiles" => {
                if self.profiles.len() >= 2 {
                    actions.push(btn("ed:compare", self.t("Compare", "مقایسه")));
                }
                actions.push(json!({"a":"import","file":"open","label":self.t("Import","ورود")}));
                actions.push(btn("ed:capture", self.t("Capture", "برداشت")));
                actions.push(json!({"a":"ed:new","primary":true,"label":self.t("New profile","پروفایل جدید")}));
                self.profiles_view(false)
            }
            "editor" | "automations" => {
                if self.page == "editor" {
                    title = self.t("Edit profile", "ویرایش پروفایل")
                }
                self.edit_page()
            }
            "network" => {
                actions.push(btn("net:reload", self.t("Refresh", "تازه‌خوانی")));
                self.internet_page()
            }
            "history" => self.history_page(),
            "diagnostics" => {
                actions.push(btn("nav:resources", self.t("Performance", "کارایی")));
                self.diagnostics_page()
            }
            "preferences" => {
                actions.push(btn("nav:about", self.t("About", "درباره")));
                self.preferences()
            }
            _ => {
                if self.page == "system" {
                    actions.push(btn("nav:resources", self.t("Performance", "کارایی")));
                }
                actions.push(self.pin(&self.page));
                self.category()
            }
        };
        if let Some(i) = self.suggestion
            && let Some(p) = self.profiles.get(i)
        {
            groups.insert(
                0,
                group(
                    self.name("automations"),
                    vec![row(
                        "suggest",
                        &p.name,
                        &self.notice,
                        vec![
                            btn(format!("reviewProfile:{i}"), self.t("Review", "مرور")),
                            btn("cancel", self.t("Dismiss", "بستن")),
                        ],
                    )],
                ),
            )
        }
        let mut modal = Value::Null;
        if !self.conflicts.is_empty() {
            modal = json!({"title":self.t("Draft / Profile","پیش‌نویس / پروفایل"),"message":self.conflicts.join("\n"),"actions":[btn("cancel",self.t("Cancel","لغو")),btn("merge:keep",self.t("Keep draft","نگه داشتن پیش‌نویس")),btn("merge:replace",self.t("Use profile","استفاده از پروفایل"))]})
        } else if self.mapping.is_some() {
            let mut opts = self
                .outputs
                .iter()
                .map(|o| self.output_name(&o.id))
                .collect::<Vec<_>>();
            opts.push(self.t("Skip this output", "کنار گذاشتن خروجی"));
            let fields:Vec<_>=self.unmapped().iter().enumerate().map(|(i,k)|{
 let index=self.maps.get(k).map(|id|self.outputs.iter().position(|o|o.id==*id).unwrap_or(self.outputs.len()) as i32).unwrap_or(-1);
 json!({"type":"choice","a":format!("map:{i}"),"label":if domain::is_portable(k){k.clone()}else{self.t("Disconnected output","خروجی قطع شده")},"options":opts,"value":index})
 }).collect();
            modal = json!({"title":self.t("Choose local outputs","انتخاب خروجی محلی"),"message":self.t("Mapping applies only to this review.","نگاشت فقط برای این مرور است."),"fields":fields,"actions":[btn("cancel",self.t("Cancel","لغو")),btn("preview",self.t("Review","مرور"))]});
        }
        let nav:Vec<_>=catalog::entries().iter().filter(|e|e.kind=="nav").map(|e|json!({"id":e.id,"label":e.title(self.fa),"a":format!("nav:{}",e.id),"icon":glyph(e.id)})).collect();
        json!({"groups":groups,"nav":nav,"page":self.page,"title":title,"actions":actions,"fa":self.fa,"prefs":self.prefs,"look":self.look,"back":!self.back.is_empty(),"forward":!self.forward.is_empty(),"focus":self.focus,"review":self.review,"diff":self.review_panel(),"count":self.draft.len(),"notice":self.notice,"undoable":self.runs.iter().any(|r|r.undo_of.is_none()&&r.items.iter().any(|it|it.status=="verified")),"modal":modal})
    }
}
