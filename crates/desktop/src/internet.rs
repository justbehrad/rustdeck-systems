//! Network pages use a local snapshot. Meter sampling is opt-in and bound to an adapter GUID.
use crate::{
    pages::{btn, group, row},
    state::App,
};
use deck_windows::{dns, network};
use serde_json::{Value, json};
use std::time::{Instant, SystemTime};
mod adapters;
mod facts;
mod health;
mod overview;
mod report;
mod settings;
mod subnet;
mod traffic;
mod words;
/// DNS settings are read one adapter at a time. More adapters than this keep them unread.
const DNS_READS: usize = 32;
#[derive(Default)]
pub struct Internet {
    pub tab: usize,
    adapters: Vec<Value>,
    /// The connection Windows prefers. Null when there is none or when it could not be read.
    profile: Value,
    profile_fail: Option<String>,
    fail: Option<String>,
    selected: String,
    /// When the snapshot was read, by a steady clock and by the clock on the wall.
    taken: Option<(Instant, SystemTime)>,
    clock: String,
    kept: Option<report::Kept>,
    panel: report::Panel,
    addresses: subnet::Tools,
}
impl Internet {
    pub fn reload(&mut self) {
        let profile = network::profile();
        self.profile_fail = profile.as_ref().err().cloned();
        self.profile = profile.unwrap_or_default();
        let adapters = network::adapters();
        self.fail = adapters.as_ref().err().cloned();
        self.adapters = adapters.unwrap_or_default();
        for a in self.adapters.iter_mut().take(DNS_READS) {
            match dns::read(a["id"].as_str().unwrap_or_default()) {
                Ok(settings) => a["dns_settings"] = settings,
                Err(e) => a["dns_error"] = json!(e),
            }
        }
        self.taken = Some((Instant::now(), SystemTime::now()));
        self.clock = chrono::Local::now().format("%H:%M:%S").to_string();
        if self.selected.is_empty() {
            self.selected = facts::chosen(&self.adapters, &self.profile)
                .and_then(|(a, _)| a["id"].as_str())
                .unwrap_or_default()
                .into();
        }
    }
    /// Seconds since the snapshot. The steady clock can pause while the computer sleeps, and
    /// the other one can be set back, so the larger answer counts.
    fn age(&self) -> u64 {
        self.taken.map_or(0, |(steady, wall)| {
            let wall = wall.elapsed().unwrap_or_default();
            steady.elapsed().max(wall).as_secs()
        })
    }
    fn snapshot(&self) -> Value {
        json!({"adapters":self.adapters,"profile":self.profile})
    }
}
const TABS: [(&str, &str, &str); 8] = [
    (
        "Overview",
        "نمای کلی",
        "internet wifi شبکه اینترنت وای فای اتصال سیگنال امنیت رومینگ متصل metered authentication network connection status signal",
    ),
    (
        "Adapters",
        "آداپتورها",
        "ip ipv4 ipv6 آدرس دی ان اس dns mac dhcp mtu gateway adapter details network کارت شبکه تنظیمات آی پی دروازه",
    ),
    (
        "Traffic",
        "ترافیک",
        "live monitor traffic data usage bandwidth budget alert csv speed download upload سرعت لحظه ای مصرف بودجه هشدار پهنای باند دانلود آپلود ترافیک packet errors",
    ),
    (
        "Tests",
        "آزمون‌ها",
        "speed test download internet test dns latency ping jitter tls certificate proxy https اتصال تست سرعت اینترنت تأخیر پینگ تاخیر جیتر نوسان گواهی سرعت سنج",
    ),
    (
        "Settings",
        "تنظیمات",
        "internet options data limit advanced network sharing تنظیمات اینترنت شبکه اشتراک گذاری تنظیمات پیشرفته",
    ),
    (
        "Health",
        "عیب‌یابی",
        "offline network internet adapter diagnostics dns gateway troubleshoot مشکلات شبکه عیب یابی اینترنت آفلاین خطا",
    ),
    (
        "Calculator",
        "ماشین حساب",
        "download upload transfer time estimate speed file size bandwidth allowance overhead calculator محاسبه زمان دانلود آپلود سرعت حجم فایل سهمیه سقف سربار",
    ),
    (
        "Subnet",
        "زیرشبکه",
        "cidr subnet calculator ip ipv4 ipv6 address range hosts prefix mask broadcast network split summarize supernet overlap contains wildcard reverse dns محاسبه زیر شبکه بازه نشانی ماسک وارونه پیشوند آدرس تقسیم خلاصه هم پوشانی",
    ),
];

/// Functions inside a tab that people look for by name. The action opens the place itself.
const FUNCTIONS: [(&str, &str, &str, &str); 5] = [
    (
        "Network report",
        "گزارش شبکه",
        "report redacted private copy share support details network گزارش شبکه پشتیبانی کپی ارسال بدون اطلاعات شخصی",
        "net:report",
    ),
    (
        "Compare network state",
        "مقایسهٔ وضعیت شبکه",
        "compare remember snapshot changes difference before after network state مقایسه وضعیت شبکه تغییرات تفاوت قبل بعد به خاطر سپردن",
        "net:5",
    ),
    (
        "DNS source and encryption",
        "منبع و رمزگذاری DNS",
        "dns doh over https encrypted secure server automatic manual suffix registration دی ان اس رمزگذاری شده امن سرور خودکار دستی پسوند منبع",
        "net:details",
    ),
    (
        "Address origin and lifetime",
        "منبع و اعتبار نشانی",
        "ip address origin duplicate expired deprecated lease lifetime temporary private 169.254 apipa نشانی آدرس تکراری منقضی موقت اعتبار اجاره منبع",
        "net:details",
    ),
    (
        "Route priority and metric",
        "اولویت مسیر و متریک",
        "metric priority route default gateway two connections vpn متریک اولویت مسیر دروازه دو اتصال",
        "net:details",
    ),
];

fn matches(query: &str, text: &str) -> bool {
    let text = catalog::normalize(text);
    query
        .split_whitespace()
        .all(|word| text.split_whitespace().any(|w| w.starts_with(word)))
}

fn format_number(v: &Value, mode: &str) -> String {
    let Some(n) = v.as_u64() else {
        return "—".into();
    };
    if mode == "rate" {
        if n >= 1_000_000_000 {
            return format!("{:.2} Gbps", n as f64 / 1e9);
        }
        return format!("{:.1} Mbps", n as f64 / 1e6);
    }
    if mode == "bytes" {
        let mut x = n as f64;
        for unit in ["B", "KiB", "MiB", "GiB", "TiB", "PiB"] {
            if x < 1024. || unit == "PiB" {
                return format!("{x:.2} {unit}");
            }
            x /= 1024.;
        }
    }
    n.to_string()
}
impl App {
    pub fn network_action(&mut self, arg: &str, val: &str) -> Result<(), String> {
        if self.page != "network" {
            self.go("network");
            self.refresh_network_status()
        }
        match arg {
            "subnet" => {
                self.net.tab = 7;
                self.net.addresses.calculate(val);
            }
            "adapter" => {
                let index = val.parse::<usize>().map_err(|_| "2: Adapter")?;
                if let Some(id) = self.net.adapters.get(index).and_then(|a| a["id"].as_str()) {
                    self.net.selected = id.into();
                }
            }
            // Every other offline address tool keeps its own state. Example: net:ip:split.
            _ if arg.starts_with("ip:") => {
                self.net.tab = 7;
                self.net.addresses.action(&arg[3..], val)?;
            }
            "reload" => self.refresh_network_status(),
            "report" | "remember" | "compare" | "forget" => self.net_report_action(arg)?,
            // The overview opens the details of the adapter it shows, not of the one picked before.
            "health" | "details" => {
                let shown = self.net_chosen().and_then(|(a, _)| a["id"].as_str());
                if let Some(id) = shown.map(str::to_owned) {
                    self.net.selected = id;
                }
                self.net.tab = if arg == "health" { 5 } else { 1 };
            }
            _ => {
                self.net.panel = report::Panel::Closed;
                self.net.tab = arg
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n < TABS.len())
                    .ok_or("2: Network tab")?;
            }
        }
        Ok(())
    }
    fn refresh_network_status(&mut self) {
        self.net.reload();
        self.info
            .insert("network".into(), self.provider.info_one("network", self.fa));
    }
    pub fn net_search(&self, q: &str, items: &mut Vec<Value>) {
        let query = catalog::normalize(q);
        if query.is_empty() || q.starts_with('>') {
            return;
        }
        for (i, (en, fa, keywords)) in TABS.iter().enumerate() {
            if matches(&query, &format!("{en} {fa} {keywords}")) {
                items.push(json!({"label":self.t(en,fa),"a":format!("net:{i}"),"icon":"\u{e701}","group":self.name("network"),"sub":self.t("Network & internet","شبکه و اینترنت")}))
            }
        }
        for (en, fa, keywords, action) in FUNCTIONS {
            if matches(&query, &format!("{en} {fa} {keywords}")) {
                items.push(json!({"label":self.t(en,fa),"a":action,"icon":"\u{e701}","group":self.name("network"),"sub":self.t("Network & internet","شبکه و اینترنت")}))
            }
        }
    }
    /// A row with a value that can be copied. Technical text always reads left to right.
    fn net_value(&self, id: &str, title: String, text: String) -> Value {
        let t = |a: &str, b: &str| self.t(a, b);
        // A sentence about a missing value is no value. It reads in the direction of the page.
        let missing = [
            t("Unavailable", "در دسترس نیست"),
            t("None", "ندارد"),
            facts::unknown(&t),
        ];
        if missing.contains(&text) {
            return row(id, title, text, vec![]);
        }
        let copy = if text == "—" {
            vec![]
        } else {
            vec![json!({"label":self.t("Copy","کپی"),"icon":"\u{e8c8}","copy":text})]
        };
        let mut r = row(id, title, &text, copy);
        r["technical"] = json!(true);
        r
    }
    fn net_link(&self, id: &str) -> Value {
        self.item(id, false)
    }
    fn selected_adapter(&self) -> Option<&Value> {
        self.net
            .adapters
            .iter()
            .find(|a| a["id"] == self.net.selected)
    }
    /// Pages about one adapter start with the picker, also when none can be read.
    fn adapter_picker(&self) -> Value {
        let t = |a: &str, b: &str| self.t(a, b);
        let mut names: Vec<_> = self
            .net
            .adapters
            .iter()
            .map(|a| {
                format!(
                    "{}  ·  {}",
                    a["name"].as_str().unwrap_or("—"),
                    facts::State::of(a).text(&t)
                )
            })
            .collect();
        let index = self
            .net
            .adapters
            .iter()
            .position(|a| a["id"] == self.net.selected)
            .unwrap_or_else(|| {
                names.push(t("No adapter selected", "آداپتوری انتخاب نشده"));
                names.len() - 1
            });
        let about = self
            .selected_adapter()
            .and_then(|a| a["description"].as_str())
            .map_or_else(|| t("Unavailable", "در دسترس نیست"), str::to_owned);
        row(
            "adapters",
            t("Network adapter", "آداپتور شبکه"),
            about,
            vec![
                json!({"type":"choice","a":"net:adapter","label":t("Select adapter","انتخاب آداپتور"),"options":names,"value":index}),
            ],
        )
    }
    /// Why there is no adapter to describe: it could not be read, there is none, or it left.
    fn net_missing(&self) -> Value {
        let t = |a: &str, b: &str| self.t(a, b);
        let (title, sub) = match &self.net.fail {
            Some(e) => (
                t("Adapters could not be read", "آداپتورها خوانده نشدند"),
                self.local_error(e),
            ),
            None if self.net.adapters.is_empty() => (
                t("No network adapter", "آداپتور شبکه وجود ندارد"),
                t(
                    "Windows lists no adapter on this computer.",
                    "ویندوز هیچ آداپتوری در این رایانه نشان نمی‌دهد.",
                ),
            ),
            None => (
                t(
                    "This adapter is no longer listed",
                    "این آداپتور دیگر در فهرست نیست",
                ),
                t("Choose another one.", "آداپتور دیگری انتخاب کنید."),
            ),
        };
        let again = btn("net:reload", t("Check again", "بررسی دوباره"));
        row("failure", title, sub, vec![again])
    }
    pub fn internet_page(&self) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        let tab = self.net.tab;
        let mut cards =
            vec![json!({"special":"tabs","active":tab,"options":TABS.map(|(en,fa,_)|t(en,fa))})];
        match tab {
            0 => cards.extend(self.net_overview()),
            1 | 2 | 5 => {
                cards.push(group("", vec![self.adapter_picker()]));
                match self.selected_adapter() {
                    None => cards.push(group("", vec![self.net_missing()])),
                    Some(a) => cards.extend(match tab {
                        5 => self.net_health(a),
                        2 => self.net_traffic(a),
                        _ => self.net_adapter(a),
                    }),
                }
                if tab == 5 {
                    cards.extend(self.net_report(self.selected_adapter()));
                }
            }
            3 => cards.push(json!({"special":"tests"})),
            6 => cards.push(json!({"special":"planner"})),
            7 => cards.push(self.net.addresses.panel(&t)),
            _ => cards.extend(self.net_settings()),
        }
        cards
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_functions_are_found_in_both_languages() {
        let find = |text: &str| {
            let query = catalog::normalize(text);
            FUNCTIONS
                .iter()
                .filter(|(en, fa, words, _)| matches(&query, &format!("{en} {fa} {words}")))
                .map(|(en, ..)| *en)
                .collect::<Vec<_>>()
        };
        for (text, expected) in [
            ("network report", "Network report"),
            ("گزارش شبکه", "Network report"),
            ("compare network", "Compare network state"),
            ("مقایسه وضعیت", "Compare network state"),
            ("dns over https", "DNS source and encryption"),
            ("رمزگذاری dns", "DNS source and encryption"),
            ("169.254", "Address origin and lifetime"),
            ("نشانی تکراری", "Address origin and lifetime"),
            ("route metric", "Route priority and metric"),
            ("اولویت مسیر", "Route priority and metric"),
        ] {
            assert!(find(text).contains(&expected), "{text}");
        }
        assert!(find("printer").is_empty());
        for (_, _, _, action) in FUNCTIONS {
            assert!(action.starts_with("net:"));
        }
    }
    #[test]
    fn distinguishes_link_rate_from_bytes() {
        assert_eq!(format_number(&json!(100_000_000), "rate"), "100.0 Mbps");
        assert_eq!(format_number(&json!(1048576), "bytes"), "1.00 MiB");
        assert_eq!(format_number(&Value::Null, "rate"), "—");
    }
}
