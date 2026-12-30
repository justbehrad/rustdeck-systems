//! Run inspection and privacy-preserving, user-initiated diagnostics.
use crate::pages::{btn, date, group, row};
use crate::state::App;
use domain::{Run, SettingsProvider};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct History {
    pub checked: u64,
    retried: BTreeMap<String, u64>,
    expanded: Option<String>,
    filters: Filters,
    show_filters: bool,
    preview: Option<String>,
    only_issues: bool,
}

#[derive(Default)]
struct Filters {
    time: usize,
    source: usize,
    outcome: usize,
    profile: String,
    oldest: bool,
}

const DAY: u64 = 86_400_000;

/// Count individual outcomes, including the unverified part of a partial run.
fn outcome_counts(run: &Run) -> (usize, usize) {
    let mut verified = 0;
    let mut uncertain = 0;
    for item in &run.items {
        match item.status.as_str() {
            "verified" => verified += 1,
            "uncertain" | "pending" => uncertain += 1,
            _ => {}
        }
    }
    (verified, uncertain)
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn source(run: &Run) -> usize {
    if run.undo_of.is_some() {
        4
    } else if run.source == "cli" {
        3
    } else if run.profile.is_some() {
        2
    } else {
        1
    }
}

impl Filters {
    fn active(&self) -> bool {
        self.time + self.source + self.outcome > 0 || !self.profile.trim().is_empty()
    }
    fn matches(&self, run: &Run, at: u64) -> bool {
        let age = at.saturating_sub(run.time);
        let within = match self.time {
            1 => age <= DAY,
            2 => age <= DAY * 7,
            3 => age <= DAY * 30,
            _ => true,
        };
        let result = match self.outcome {
            1 => run.status == "verified",
            2 => run.status == "partial",
            3 => run.status == "failed",
            4 => outcome_counts(run).1 > 0,
            _ => true,
        };
        within
            && result
            && (self.source == 0 || self.source == source(run))
            && domain::normalize(run.profile.as_deref().unwrap_or_default())
                .contains(&domain::normalize(&self.profile))
    }
}

fn choice(action: &str, title: String, value: usize, options: Vec<String>) -> Value {
    row(
        action,
        &title,
        "",
        vec![json!({"a":action,"type":"choice","label":title,"value":value,"options":options})],
    )
}

fn copy(title: String, text: &str) -> Value {
    let mut button = btn("hist:copy", title);
    button["copy"] = json!(text);
    button
}

impl App {
    fn history_label(&self, s: &str) -> String {
        match s {
            "verified" => self.t("Verified", "تأیید شد"),
            "partial" => self.t("Partly applied", "بخشی اعمال شد"),
            "failed" => self.t("Failed", "ناموفق"),
            "uncertain" => self.t("Unverified", "نامطمئن"),
            "pending" => self.t("Interrupted", "ناتمام"),
            "skipped" => self.t("Skipped", "اجرا نشد"),
            _ => self.t("Unknown", "نامشخص"),
        }
    }

    fn history_sources(&self) -> Vec<String> {
        vec![
            self.t("All sources", "همهٔ منابع"),
            self.t("Manual changes", "تغییرات دستی"),
            self.t("Profile", "پروفایل"),
            self.t("Command line", "خط فرمان"),
            self.t("Undo", "بازگشت"),
        ]
    }

    fn filter_group(&self) -> Value {
        let f = &self.hist.filters;
        let mut rows = vec![
            choice(
                "hist:time",
                self.t("Time", "زمان"),
                f.time,
                vec![
                    self.t("All time", "همهٔ زمان‌ها"),
                    self.t("Last 24 hours", "۲۴ ساعت اخیر"),
                    self.t("Last 7 days", "۷ روز اخیر"),
                    self.t("Last 30 days", "۳۰ روز اخیر"),
                ],
            ),
            choice(
                "hist:source",
                self.t("Source", "منبع"),
                f.source,
                self.history_sources(),
            ),
            choice(
                "hist:outcome",
                self.t("Result", "نتیجه"),
                f.outcome,
                vec![
                    self.t("All results", "همهٔ نتایج"),
                    self.history_label("verified"),
                    self.history_label("partial"),
                    self.history_label("failed"),
                    self.t("Needs checking", "نیاز به بررسی"),
                ],
            ),
        ];
        let name = self.t("Profile name", "نام پروفایل");
        rows.push(row(
            "hist:profile",
            &name,
            "",
            vec![json!({"a":"hist:profile","type":"input","value":f.profile,"label":name})],
        ));
        group(self.t("Filters", "فیلترها"), rows)
    }

    fn run_details(&self, run: &Run) -> Vec<Value> {
        let mut rows = vec![];
        let mut actions = vec![copy(self.t("Copy ID", "کپی شناسه"), &run.id)];
        if let Some(id) = &run.undo_of
            && self.runs.iter().any(|r| r.id == *id)
        {
            actions.push(btn(
                format!("hist:run:{id}"),
                self.t("Original run", "اجرای اصلی"),
            ));
        }
        let title = self.t("Run ID", "شناسهٔ اجرا");
        rows.push(row(
            &format!("details-{}", run.id),
            title,
            format!("\u{2066}{}\u{2069}", run.id),
            actions,
        ));
        for (i, item) in run.items.iter().enumerate() {
            let b = &item.before;
            let name = self.name(&b.id);
            let before = self.display(&b.id, &b.value);
            let requested = self.display(&b.id, &domain::display_value(&b.id, &item.requested));
            let reading = item
                .verified
                .as_ref()
                .map(|v| self.display(&b.id, &v.value))
                .unwrap_or_else(|| "—".into());
            let mut sub = format!(
                "{} · {}\n{} {}    {} {}    {} {}",
                self.output_name(&b.target),
                self.history_label(&item.status),
                self.t("Before", "پیشین"),
                before,
                self.t("Requested", "درخواست"),
                requested,
                self.t("Read back", "بازخوانی"),
                reading
            );
            if matches!(item.status.as_str(), "pending" | "uncertain") {
                sub.push_str(&self.t(
                    "\nCheck the current setting before making another change. This item will not be retried or undone.",
                    "\nپیش از تغییر بعدی، مقدار فعلی را بررسی کنید. این مورد دوباره اجرا یا بازگردانده نمی‌شود.",
                ));
            }
            if let Some(error) = &item.error {
                sub.push('\n');
                sub.push_str(&self.local_error(error));
            }
            if item.status == "verified"
                && run.undo_of.is_none()
                && let Some(after) = &item.verified
            {
                if b.raw.get("scope") != after.raw.get("scope") || !b.same_key(after) {
                    sub.push_str(&self.t(
                        "\nUndo unavailable. The original target could not be verified.",
                        "\nبازگشت ممکن نیست. مقصد اولیه تأیید نشد.",
                    ));
                } else if self.runs.iter().any(|r| {
                    r.undo_of.as_ref() == Some(&run.id)
                        && r.items
                            .iter()
                            .any(|i| i.status == "verified" && i.before.same_key(b))
                }) {
                    sub.push_str(&self.t("\nAlready restored.", "\nپیش‌تر بازگردانده شد."));
                } else if let Some(current) = self.observed(&b.id).filter(|v| v.same_key(after)) {
                    if after.raw.get("scope") != current.raw.get("scope") {
                        sub.push_str(&self.t(
                            "\nThe device or settings context changed. Restore the original context before undoing.",
                            "\nدستگاه یا شرایط تنظیم تغییر کرده است. پیش از بازگشت، شرایط اولیه را برقرار کنید.",
                        ));
                    } else if !after.unchanged(current) {
                        let value = self.display(&b.id, &current.value);
                        sub.push('\n');
                        sub.push_str(&self.t(
                            &format!("Changed since this run. Current value {value} will be kept."),
                            &format!("بعد از این اجرا تغییر کرد. مقدار فعلی {value} حفظ می‌شود."),
                        ));
                    }
                } else if b.id.starts_with("audio.")
                    && !self.outputs.iter().any(|o| o.id == b.target)
                {
                    sub.push_str(&self.t(
                        "\nReconnect the original output before undoing.",
                        "\nپیش از بازگشت، خروجی اصلی را متصل کنید.",
                    ));
                }
            }
            rows.push(row(&format!("run-{}-{i}", run.id), name, sub, vec![]));
        }
        rows
    }

    pub fn history_page(&self) -> Vec<Value> {
        let mut groups = Vec::new();
        if self.disabled {
            groups.push(group(
                self.t("History is off", "تاریخچه خاموش است"),
                vec![row(
                    "history-disabled",
                    self.t("Session only", "فقط در این نشست"),
                    self.t(
                        "Closing RustDeck clears these runs and their undo information.",
                        "با بستن برنامه، اجراهای این نشست و اطلاعات بازگشت پاک می‌شوند.",
                    ),
                    vec![btn("nav:preferences", self.name("preferences"))],
                )],
            ));
        }
        if self.runs.is_empty() {
            groups.push(group(
                self.t("Recent runs", "اجراهای اخیر"),
                vec![row(
                    "empty-history",
                    self.t("No recorded runs", "اجرایی ثبت نشده است"),
                    self.t(
                        "After you apply a change, inspect its result here.",
                        "پس از اعمال تغییر، نتیجه را اینجا بررسی کنید.",
                    ),
                    vec![btn("nav:home", self.name("home"))],
                )],
            ));
            return groups;
        }
        let f = &self.hist.filters;
        let mut tools = vec![btn(
            "hist:filters",
            if self.hist.show_filters {
                self.t("Hide filters", "بستن فیلترها")
            } else {
                self.t("Filters", "فیلترها")
            },
        )];
        if f.active() {
            tools.push(btn(
                "hist:reset",
                self.t("Clear filters", "پاک کردن فیلترها"),
            ))
        }
        let order = self.t("Sort by time", "ترتیب زمانی");
        let labels = [
            self.t("Newest first", "تازه‌ترین ابتدا"),
            self.t("Oldest first", "قدیمی‌ترین ابتدا"),
        ];
        tools.push(json!({"type":"choice","label":order,"a":"hist:sort","value":usize::from(f.oldest),"options":labels}));
        groups.push(group(
            self.t("Run history", "سابقهٔ اجراها"),
            vec![row("hist:tools", order, "", tools)],
        ));
        if self.hist.show_filters {
            groups.push(self.filter_group())
        }
        let at = now();
        let mut runs: Vec<_> = self.runs.iter().filter(|r| f.matches(r, at)).collect();
        if f.oldest {
            runs.reverse()
        }
        let mut rows = Vec::new();
        let sources = self.history_sources();
        for run in runs {
            let open = self.hist.expanded.as_ref() == Some(&run.id);
            let src = &sources[source(run)];
            let title = run
                .profile
                .as_ref()
                .map(|p| format!("{p} · {src}"))
                .unwrap_or_else(|| src.clone());
            let (verified, uncertain) = outcome_counts(run);
            let total = run.items.len();
            let mut sub = format!("{}  ·  {}", date(run.time), self.history_label(&run.status));
            if total > 1 {
                sub.push_str(&self.t(
                    &format!("  ·  {verified} of {total} verified"),
                    &format!("  ·  {verified} از {total} تأیید شد"),
                ));
            }
            if uncertain > 0 {
                sub.push_str(&self.t(
                    &format!("  ·  Needs checking ({uncertain})"),
                    &format!("  ·  {uncertain} مورد نیازمند بررسی"),
                ));
            }
            let mut buttons = vec![btn(
                format!("hist:toggle:{}", run.id),
                if open {
                    self.t("Collapse", "بستن")
                } else {
                    self.t("Details", "جزئیات")
                },
            )];
            if run.undo_of.is_none() && run.status != "pending" && verified > 0 {
                buttons.push(btn(
                    format!("undo:{}", run.id),
                    self.t("Review undo", "مرور بازگشت"),
                ));
            }
            rows.push(row(&format!("history/run/{}", run.id), title, sub, buttons));
            if open {
                rows.extend(self.run_details(run))
            }
        }
        if rows.is_empty() {
            rows.push(row(
                "empty-results",
                self.t("No matching runs", "اجرای مطابق پیدا نشد"),
                "",
                vec![btn(
                    "hist:reset",
                    self.t("Clear filters", "پاک کردن فیلترها"),
                )],
            ))
        }
        groups.push(group(self.t("Results", "نتایج"), rows));
        let text = self.t(
            "Clearing history removes undo information. Windows settings stay unchanged.",
            "حذف تاریخچه، اطلاعات بازگشت را پاک می‌کند. تنظیمات ویندوز تغییری نمی‌کنند.",
        );
        let mut clear = btn("clearHistory", self.t("Clear history", "حذف تاریخچه"));
        clear["confirm"] = json!(text);
        groups.push(group(
            self.t("Local data", "داده‌های محلی"),
            vec![row(
                "history-clear",
                self.t("Remove all runs", "پاک کردن همهٔ اجراها"),
                text,
                vec![clear],
            )],
        ));
        groups
    }

    fn probe(&self, id: &str) -> (&'static str, Option<String>, u64) {
        let checked = self
            .hist
            .checked
            .max(self.hist.retried.get(id).copied().unwrap_or_default());
        if let Some(key) = id.strip_prefix("info.") {
            return match self.info.get(key) {
                Some(Ok(_)) => ("ok", None, checked),
                Some(Err(e)) => ("unavailable", Some(error_code(e)), checked),
                None => ("unchecked", None, 0),
            };
        }
        match self.obs.get(id) {
            Some(Ok(v)) => ("ok", None, v.time),
            Some(Err(e)) => ("unavailable", Some(error_code(e)), checked),
            None => ("unchecked", None, 0),
        }
    }

    fn windows_build(&self) -> Option<&str> {
        self.info
            .get("build")
            .and_then(|r| r.as_ref().ok())
            .filter(|s| {
                s.len() <= 32
                    && s.split('.').count() == 4
                    && s.split('.').all(|n| n.parse::<u16>().is_ok())
            })
            .map(String::as_str)
    }

    fn report_payload(&self) -> Value {
        // Use an explicit allowlist. Do not copy raw errors or values into the report.
        let build = self.windows_build();
        let mut probes = BTreeMap::new();
        for entry in catalog::entries()
            .iter()
            .filter(|e| matches!(e.kind, "direct" | "info"))
        {
            let (status, code, time) = self.probe(entry.id);
            probes.insert(
                entry.id,
                json!({"status":status,"code":code,"checkedUtcMs":time}),
            );
        }
        json!({"appVersion":env!("CARGO_PKG_VERSION"),"windowsBuild":build,"checks":probes})
    }

    pub fn diagnostics_page(&self) -> Vec<Value> {
        let mut sections = Vec::new();
        let version = format!("RustDeck Systems  {}", env!("CARGO_PKG_VERSION"));
        let build = self
            .windows_build()
            .map(|b| format!("Windows  {b}"))
            .unwrap_or_else(|| self.t("Windows build unavailable", "بیلد ویندوز در دسترس نیست"));
        let mut actions = vec![
            btn("refresh", self.t("Check all", "بررسی همه")),
            btn(
                "hist:issues",
                if self.hist.only_issues {
                    self.t("Show all", "نمایش همه")
                } else {
                    self.t("Needs attention", "نیازمند بررسی")
                },
            ),
        ];
        if self.hist.preview.is_none() {
            actions.push(btn(
                "hist:preview",
                self.t("Preview report", "پیش‌نمایش گزارش"),
            ))
        }
        let mut by_category: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
        let mut read = 0;
        let mut unavailable = 0;
        let mut unchecked = 0;
        if let Some(preview) = &self.hist.preview {
            let mut save = btn("hist:save", self.t("Save JSON", "ذخیرهٔ JSON"));
            save["file"] = json!("save");
            sections.push(group(self.t("Report preview","پیش‌نمایش گزارش"),vec![
                row("report-actions",self.t("Local copy","نسخهٔ محلی"),self.t("Only versions, check times, statuses and error codes are included. Nothing is sent.","فقط نسخه‌ها، زمان بررسی، وضعیت‌ها و کدهای خطا ثبت می‌شوند. چیزی ارسال نمی‌شود."),vec![btn("hist:hide",self.t("Close","بستن")),copy(self.t("Copy","کپی"),preview),save]),
                row("report-preview",self.t("JSON snapshot","گزارش JSON"),format!("\u{2066}{preview}\u{2069}"),vec![]),
            ]));
        }
        for entry in catalog::entries()
            .iter()
            .filter(|e| matches!(e.kind, "direct" | "info"))
        {
            let (state, code, time) = self.probe(entry.id);
            let mut status = match state {
                "ok" => {
                    read += 1;
                    if self.hist.only_issues {
                        continue;
                    }
                    self.t("Read successfully", "خوانده شد")
                }
                "unchecked" => {
                    unchecked += 1;
                    self.t("Not checked", "بررسی نشده")
                }
                _ => {
                    unavailable += 1;
                    self.t("Unavailable", "در دسترس نیست")
                }
            };
            if time > 0 {
                status.push_str(&format!(" · {}", date(time)))
            }
            let mut controls = Vec::new();
            if let Some(error) = code {
                status.push_str(&format!(" · {error}"));
                controls.push(copy(self.t("Copy code", "کپی کد"), &error));
            }
            controls.push(btn(
                format!("hist:retry:{}", entry.id),
                self.t("Retry", "بررسی دوباره"),
            ));
            let category = if entry.kind == "info" {
                "info"
            } else {
                entry.category
            };
            by_category.entry(category).or_default().push(row(
                &format!("probe-{}", entry.id),
                entry.title(self.fa),
                status,
                controls,
            ));
        }
        let summary = self.t(
            &format!("{read} readable  ·  {unavailable} unavailable  ·  {unchecked} not checked"),
            &format!(
                "{read} قابل خواندن  ·  {unavailable} در دسترس نیست  ·  {unchecked} بررسی نشده"
            ),
        );
        sections.insert(
            0,
            group(
                self.t("Local diagnostics", "عیب‌یابی محلی"),
                vec![row(
                    "diagnostics-version",
                    version,
                    format!("{build}\n{summary}"),
                    actions,
                )],
            ),
        );
        for (category, rows) in by_category {
            let title = if category == "info" {
                self.t("System information", "اطلاعات سیستم")
            } else {
                self.name(category)
            };
            sections.push(group(format!("{title} · {}", rows.len()), rows));
        }
        sections
    }

    fn retry_probe(&mut self, id: &str) -> Result<(), String> {
        let entry = catalog::find(id).ok_or("2: Unknown check.")?;
        match entry.kind {
            "info" => {
                let key = id.trim_start_matches("info.");
                self.info
                    .insert(key.into(), self.provider.info_one(key, self.fa));
            }
            "direct" if entry.category == "audio" => {
                self.refresh_audio();
                for other in catalog::entries()
                    .iter()
                    .filter(|e| e.kind == "direct" && e.category == "audio")
                {
                    self.hist.retried.insert(other.id.into(), now());
                }
            }
            "direct" => {
                self.obs.insert(id.into(), self.provider.read(id, "user"));
            }
            _ => return Err("2: Unknown check.".into()),
        }
        self.hist.retried.insert(id.into(), now());
        self.hist.preview = None;
        self.notice = if self.probe(id).0 == "ok" {
            self.t("Read successfully.", "خوانده شد.")
        } else {
            self.t(
                "Still unavailable. Check the device or permissions.",
                "هنوز در دسترس نیست. دستگاه یا مجوزها را بررسی کنید.",
            )
        };
        Ok(())
    }

    pub fn history_action(&mut self, action: &str, val: &str) -> Result<(), String> {
        let index = |max| {
            val.parse::<usize>()
                .ok()
                .filter(|&n| n <= max)
                .ok_or("2: Invalid selection.")
        };
        let (cmd, arg) = action
            .strip_prefix("hist:")
            .unwrap_or_default()
            .split_once(':')
            .unwrap_or((action.trim_start_matches("hist:"), ""));
        match cmd {
            "run" | "toggle" => {
                if cmd == "run" {
                    self.go("history");
                    self.hist.filters = Filters::default();
                    self.focus = format!("history/run/{arg}");
                }
                self.hist.expanded =
                    if cmd == "toggle" && self.hist.expanded.as_deref() == Some(arg) {
                        None
                    } else {
                        Some(arg.into())
                    };
            }
            "filters" => self.hist.show_filters = !self.hist.show_filters,
            "reset" => self.hist.filters = Filters::default(),
            "time" => self.hist.filters.time = index(3)?,
            "source" => self.hist.filters.source = index(4)?,
            "outcome" => self.hist.filters.outcome = index(4)?,
            "profile" => self.hist.filters.profile = val.into(),
            "sort" => self.hist.filters.oldest = index(1)? == 1,
            "issues" => self.hist.only_issues = !self.hist.only_issues,
            "retry" => self.retry_probe(arg)?,
            "preview" => {
                self.hist.preview = Some(
                    serde_json::to_string_pretty(&self.report_payload())
                        .map_err(|e| e.to_string())?,
                )
            }
            "hide" => self.hist.preview = None,
            "copy" => {}
            "save" => {
                let text = self
                    .hist
                    .preview
                    .as_deref()
                    .ok_or("2: Preview the report first.")?;
                if !val.is_empty() {
                    save_report(Path::new(val), text)?;
                    self.notice = self.t("Report saved locally.", "گزارش به‌صورت محلی ذخیره شد.");
                }
            }
            _ => return Err("2: Unknown history action.".into()),
        }
        Ok(())
    }
}

/// Preserve diagnostic codes only. Error strings may include a user or device name.
fn error_code(error: &str) -> String {
    let code = error
        .rsplit_once('(')
        .and_then(|(_, s)| s.strip_suffix(')'));
    if let Some(s) = code
        && (s.parse::<u32>().is_ok()
            || s.strip_prefix("0x")
                .is_some_and(|x| x.len() == 8 && x.bytes().all(|c| c.is_ascii_hexdigit())))
    {
        return s.into();
    }
    error
        .split_once(':')
        .map(|(code, _)| code)
        .filter(|code| matches!(*code, "1" | "2" | "3" | "4" | "5"))
        .unwrap_or("unavailable")
        .into()
}

/// The save picker confirms overwrites. Replace the destination only after a fully
/// written file is on disk, never stream into the user's existing file.
fn save_report(path: &Path, text: &str) -> Result<(), String> {
    let Some(parent) = path.parent().filter(|p| p.is_absolute()) else {
        return Err("2: Select a JSON file.".into());
    };
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        return Err("2: Select a JSON file.".into());
    }
    let mut file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|_| "3: Cannot create the report in this folder.")?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.as_file().sync_all())
        .map_err(|_| "3: Cannot write the report.")?;
    file.persist(path)
        .map_err(|_| "3: Cannot save the report. Choose a different file.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_excludes_sensitive_error_text() {
        assert_eq!(
            error_code("3: Device C:\\private (0x80070005)"),
            "0x80070005"
        );
        assert_eq!(error_code("3: Device (123)"), "123");
        assert_eq!(error_code("3: Device (private identifier)"), "3");
        assert_eq!(error_code("Personal information"), "unavailable");
    }
    #[test]
    fn report_requires_json_destination() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("test.json");
        save_report(&target, "{}").unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "{}");
        assert!(save_report(&folder.path().join("test.db"), "{}").is_err());
    }
    #[test]
    fn interrupted_and_uncertain_items_are_visible_inside_a_partial_run() {
        let mut run = Run {
            id: "partial".into(),
            time: 1,
            source: "manual".into(),
            profile: None,
            undo_of: None,
            status: "partial".into(),
            items: vec![],
        };
        let filter = Filters {
            outcome: 4,
            ..Filters::default()
        };
        for status in ["verified", "skipped", "failed", "pending", "uncertain"] {
            let before = domain::ObservedValue {
                id: "mouse.speed".into(),
                target: "user".into(),
                value: json!(8),
                raw: json!(8),
                time: 1,
            };
            run.items.push(domain::RunItem {
                before,
                requested: json!(9),
                verified: None,
                status: status.into(),
                error: None,
            });
            assert_eq!(
                filter.matches(&run, 1),
                matches!(status, "pending" | "uncertain")
            );
        }
        assert_eq!(outcome_counts(&run), (1, 2));
    }

    #[test]
    fn history_preserves_filter_semantics() {
        let run = Run {
            id: "id".into(),
            time: 1,
            source: "profile".into(),
            profile: Some("کار روزانه".into()),
            undo_of: None,
            status: "partial".into(),
            items: Vec::new(),
        };
        let mut f = Filters {
            time: 2,
            source: 2,
            outcome: 2,
            profile: "كار‌روزانه".into(),
            oldest: false,
        };
        assert!(f.matches(&run, DAY * 6));
        assert!(!f.matches(&run, DAY * 8));
        f.source = 1;
        assert!(!f.matches(&run, DAY * 6));
    }
}
