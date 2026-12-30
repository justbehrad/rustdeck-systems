//! Network pages use a local snapshot. Meter sampling is opt-in and bound to an adapter GUID.
use crate::{
    pages::{btn, group, row},
    state::App,
};
use deck_windows::network;
use serde_json::{Value, json};
mod adapters;
mod health;
mod overview;
mod settings;
mod subnet;
mod traffic;
#[derive(Default)]
pub struct Internet {
    pub tab: usize,
    adapters: Vec<Value>,
    profile: Value,
    fail: Option<String>,
    selected: String,
    addresses: subnet::Tools,
}
impl Internet {
    pub fn reload(&mut self) {
        self.profile = network::profile().unwrap_or_default();
        let adapters = network::adapters();
        self.fail = adapters.as_ref().err().cloned();
        self.adapters = adapters.unwrap_or_default();
        if self.selected.is_empty() {
            self.selected = self
                .adapters
                .iter()
                .find(|a| a["id"] == self.profile["id"])
                .or_else(|| self.adapters.iter().find(|a| a["up"] == true))
                .or(self.adapters.first())
                .and_then(|a| a["id"].as_str())
                .unwrap_or_default()
                .into();
        }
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
            _ => {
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
            let haystack = catalog::normalize(&format!("{en} {fa} {keywords}"));
            if query
                .split_whitespace()
                .all(|word| haystack.split_whitespace().any(|w| w.starts_with(word)))
            {
                items.push(json!({"label":self.t(en,fa),"a":format!("net:{i}"),"icon":"\u{e701}","group":self.name("network"),"sub":self.t("Network & internet","شبکه و اینترنت")}))
            }
        }
    }
    /// A row with a value that can be copied. Technical text always reads left to right.
    fn net_value(&self, id: &str, title: String, text: String) -> Value {
        let copy = if text == "—" || text == self.t("Unavailable", "در دسترس نیست") {
            vec![]
        } else {
            vec![json!({"label":self.t("Copy","کپی"),"icon":"\u{e8c8}","copy":text})]
        };
        let mut r = row(id, title, &text, copy);
        r["technical"] = json!(true);
        r
    }
    fn yes_no(&self, v: &Value) -> String {
        match v.as_bool() {
            Some(true) => self.t("Yes", "بله"),
            Some(false) => self.t("No", "خیر"),
            None => self.t("Unavailable", "در دسترس نیست"),
        }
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
                    if a["up"] == true {
                        t("Up", "وصل")
                    } else {
                        t("Down", "قطع")
                    }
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
                    None => cards.push(group(
                        "",
                        vec![row(
                            "failure",
                            t("Unavailable", "در دسترس نیست"),
                            self.net.fail.as_deref().unwrap_or(""),
                            vec![btn("net:reload", t("Retry", "تلاش مجدد"))],
                        )],
                    )),
                    Some(a) => cards.extend(match tab {
                        5 => self.net_health(a),
                        2 => self.net_traffic(a),
                        _ => self.net_adapter(a),
                    }),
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
    fn distinguishes_link_rate_from_bytes() {
        assert_eq!(format_number(&json!(100_000_000), "rate"), "100.0 Mbps");
        assert_eq!(format_number(&json!(1048576), "bytes"), "1.00 MiB");
        assert_eq!(format_number(&Value::Null, "rate"), "—");
    }
}
