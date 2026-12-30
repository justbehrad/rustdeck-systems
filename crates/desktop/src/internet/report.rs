//! A redacted text a person can share, and a comparison with one reading kept in memory.
//! The text is built from an allowlist: fixed words, counts and numbers. No text that Windows,
//! a driver or a network provided is ever copied into it. Nothing here is stored or sent.
use super::{
    facts::{self, State, Text},
    format_number,
    health::{self, Finding, Level, Reading},
    words::{self, word, yes_no},
};
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::{Value, json};

/// One reading kept until the person forgets it or the application closes.
pub(super) struct Kept {
    pub clock: String,
    pub data: Value,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) enum Panel {
    #[default]
    Closed,
    Preview,
    Changes,
}

/// "origin 2, other origin 1" in the order of the word list.
fn tally(rows: &[&Value], key: &str, words: words::Words, t: Text) -> String {
    let mut parts: Vec<(String, usize)> = Vec::new();
    for r in rows {
        let text = word(&r[key], words, t);
        match parts.iter_mut().find(|(known, _)| *known == text) {
            Some((_, count)) => *count += 1,
            None => parts.push((text, 1)),
        }
    }
    let parts: Vec<_> = parts.iter().map(|(s, n)| format!("{s} {n}")).collect();
    parts.join(&t(", ", "، "))
}

/// "IPv4 25 (automatic)". Windows can choose the metric itself.
pub(super) fn metrics(a: &Value, t: Text) -> String {
    let rows = [
        ("IPv4", "metric", "auto_metric"),
        ("IPv6", "metric6", "auto_metric6"),
    ];
    let rows = rows
        .iter()
        .filter(|(_, key, _)| a[*key].as_u64().is_some_and(|n| n > 0));
    let rows: Vec<_> = rows
        .map(|(name, key, auto)| {
            let source = match a[*auto].as_bool() {
                Some(true) => t(" (automatic)", " (خودکار)"),
                Some(false) => t(" (set by hand)", " (دستی)"),
                None => String::new(),
            };
            format!("{name} {}{source}", a[*key])
        })
        .collect();
    if rows.is_empty() {
        facts::unknown(t)
    } else {
        rows.join(&t(", ", "، "))
    }
}

/// Every string of the snapshot is only looked up in a word list, never printed.
fn redacted(r: &Reading, found: &[Finding], build: Option<&str>, t: Text) -> String {
    let a = r.adapter;
    let count = |state: State| r.all.iter().filter(|a| State::of(a) == state).count();
    let mut lines = vec![t(
        concat!(
            "RustDeck Systems ",
            env!("CARGO_PKG_VERSION"),
            ", network report"
        ),
        concat!("گزارش شبکه، RustDeck Systems ", env!("CARGO_PKG_VERSION")),
    )];
    let size = |a: &Value| facts::mtu_text(a).unwrap_or_else(|| facts::unknown(t));
    let mut add = |en: &str, fa: &str, text: String| lines.push(format!("{}: {text}", t(en, fa)));
    // A version consists of digits and dots. Anything else stays out.
    if let Some(build) = build.filter(|b| b.chars().all(|c| c.is_ascii_digit() || c == '.')) {
        add("Windows", "ویندوز", build.to_owned());
    }
    let (all, up, off) = (
        r.all.len(),
        count(State::Connected),
        count(State::TurnedOff),
    );
    add(
        "Adapters",
        "آداپتورها",
        t(
            &format!("{all} ({up} connected, {off} turned off)"),
            &format!("{all} ({up} وصل، {off} خاموش)"),
        ),
    );
    // Default adapter names often coincide with generic kind labels. Keep the
    // shareable text distinct from those names, using only fixed vocabulary.
    let mut kind = word(&a["kind"], words::KINDS, t);
    if r.all.iter().any(|adapter| {
        adapter["name"]
            .as_str()
            .is_some_and(|name| name.eq_ignore_ascii_case(&kind))
    }) {
        kind = match a["kind"].as_str() {
            Some("Wi-Fi") => t("Wireless LAN", "شبکهٔ محلی بی‌سیم"),
            Some("Ethernet") => t("Wired LAN", "شبکهٔ محلی سیمی"),
            _ => t("Network interface", "رابط شبکه"),
        };
    }
    add(
        "Selected adapter",
        "آداپتور انتخاب‌شده",
        [
            kind,
            word(&a["class"], words::CLASSES, t),
            State::of(a).text(t),
        ]
        .join(&t(", ", "، ")),
    );
    let preferred = match r.profile["id"].as_str() {
        Some(id) => json!(a["id"] == id),
        None => json!(false),
    };
    add(
        "Preferred by Windows for the internet",
        "انتخاب ویندوز برای اینترنت",
        yes_no(&preferred, t),
    );
    for (family, en, fa) in [
        (4, "IPv4 addresses", "نشانی‌های IPv4"),
        (6, "IPv6 addresses", "نشانی‌های IPv6"),
    ] {
        add(
            en,
            fa,
            match facts::addresses(a, family) {
                None => facts::unknown(t),
                Some(rows) if rows.is_empty() => "0".into(),
                Some(rows) => format!(
                    "{} ({}; {})",
                    rows.len(),
                    tally(&rows, "origin", words::ORIGINS, t),
                    tally(&rows, "state", words::ADDRESS_STATES, t)
                ),
            },
        );
    }
    let routes = |family| match facts::has_default_route(a, family) {
        Some(yes) => yes_no(&json!(yes), t),
        None => facts::unknown(t),
    };
    add(
        "Default gateway",
        "دروازهٔ پیش‌فرض",
        format!("IPv4 {}{}IPv6 {}", routes(4), t(", ", "، "), routes(6)),
    );
    add(
        "DNS servers",
        "سرورهای DNS",
        match facts::dns(a) {
            Some(servers) => format!("{} ({})", servers.len(), health::dns_sources(a, t)),
            None => facts::unknown(t),
        },
    );
    add(
        "Encrypted DNS servers",
        "سرورهای DNS رمزگذاری‌شده",
        match encrypted(a) {
            Some(n) => n.to_string(),
            None => facts::unknown(t),
        },
    );
    add(
        "Automatic IPv4 (DHCP)",
        "IPv4 خودکار (DHCP)",
        yes_no(&a["dhcp"], t),
    );
    add("Packet size (MTU)", "اندازهٔ بسته (MTU)", size(a));
    add("Metric", "متریک", metrics(a, t));
    add(
        "Link speed",
        "سرعت لینک",
        format!(
            "{} / {}",
            format_number(&a["rx_speed"], "rate"),
            format_number(&a["tx_speed"], "rate")
        ),
    );
    for (fault, en, fa) in [
        ("errors", "Packets with errors", "بسته‌های دارای خطا"),
        ("drops", "Discarded packets", "بسته‌های کنار گذاشته‌شده"),
    ] {
        let part = |side| {
            facts::share(a, side, fault)
                .map_or_else(|| facts::unknown(t), |s| health::percent(s, t))
        };
        add(
            en,
            fa,
            format!(
                "{} {}, {} {}",
                t("received", "دریافت"),
                part("rx"),
                t("sent", "ارسال"),
                part("tx")
            ),
        );
    }
    if preferred == true {
        let p = r.profile;
        add(
            "Internet state in Windows",
            "وضعیت اینترنت در ویندوز",
            word(&p["level"], words::LEVELS, t),
        );
        add("Cost", "هزینه", word(&p["cost"], words::COSTS, t));
        add("Roaming", "رومینگ", yes_no(&p["roaming"], t));
    }
    add("Findings", "یافته‌ها", found.len().to_string());
    for f in found {
        let level = match f.level {
            Level::Problem => t("problem", "مشکل"),
            Level::Check => t("worth checking", "نیازمند بررسی"),
            Level::Note => t("for information", "برای اطلاع"),
        };
        // Titles are fixed sentences of this program.
        lines.push(format!("- {} ({level})", f.title));
    }
    lines.join("\n")
}

/// How many DNS servers of this adapter have an encryption setting that is on.
pub(super) fn encrypted(a: &Value) -> Option<usize> {
    let halves = ["ipv4", "ipv6"]
        .iter()
        .map(|half| &a["dns_settings"][*half]["encryption"]);
    let rows: Option<Vec<_>> = halves.map(Value::as_array).collect();
    let on = |row: &&Value| matches!(row["mode"].as_str(), Some("template" | "automatic"));
    Some(rows?.into_iter().flatten().filter(on).count())
}

fn names<'a>(snapshot: &'a Value, id: &Value) -> Option<&'a str> {
    let rows = snapshot["adapters"].as_array()?;
    rows.iter().find(|a| a["id"] == *id)?["name"].as_str()
}

/// What is different now. Shown on this page only, so it can name adapters and addresses.
fn changes(before: &Value, now: &Value, t: Text) -> (Vec<Value>, Vec<Value>) {
    let rows = |v: &Value| v["adapters"].as_array().cloned().unwrap_or_default();
    let (old, new) = (rows(before), rows(now));
    let (mut changed, mut counters) = (Vec::new(), Vec::new());
    let was = |a: String, b: String| {
        t(
            &format!("Was {a}, now {b}."),
            &format!("قبلاً {a}، اکنون {b}."),
        )
    };
    let name = |a: &Value| a["name"].as_str().unwrap_or("—").to_owned();
    for a in &new {
        let Some(b) = old.iter().find(|b| b["id"] == a["id"]) else {
            changed.push(row("", name(a), t("New adapter.", "آداپتور تازه."), vec![]));
            continue;
        };
        let mut add = |what: String, text: String, technical: bool| {
            let mut r = row("", format!("{} · {what}", name(a)), text, vec![]);
            r["technical"] = json!(technical);
            changed.push(r);
        };
        if b["name"] != a["name"] {
            add(t("New name", "نام تازه"), was(name(b), name(a)), false);
        }
        let (x, y) = (State::of(b), State::of(a));
        if x != y {
            add(t("State", "وضعیت"), was(x.text(t), y.text(t)), false);
        }
        for (key, new_en, new_fa, gone_en, gone_fa) in [
            (
                "ipv4",
                "New address",
                "نشانی تازه",
                "Address gone",
                "نشانی حذف‌شده",
            ),
            (
                "ipv6",
                "New address",
                "نشانی تازه",
                "Address gone",
                "نشانی حذف‌شده",
            ),
            (
                "gateway",
                "New gateway",
                "دروازهٔ تازه",
                "Gateway gone",
                "دروازهٔ حذف‌شده",
            ),
            (
                "dns",
                "New DNS server",
                "سرور DNS تازه",
                "DNS server gone",
                "سرور DNS حذف‌شده",
            ),
        ] {
            let (x, y) = (facts::list(b, key), facts::list(a, key));
            let only = |a: &[&str], b: &[&str]| {
                let rows: Vec<_> = a.iter().filter(|v| !b.contains(v)).copied().collect();
                rows.join("\n")
            };
            for (text, title) in [
                (only(&y, &x), t(new_en, new_fa)),
                (only(&x, &y), t(gone_en, gone_fa)),
            ] {
                if !text.is_empty() {
                    add(title, text, true);
                }
            }
        }
        let size = |a: &Value| facts::mtu_text(a).unwrap_or_else(|| facts::unknown(t));
        let speed = |a: &Value| {
            format!(
                "\u{2066}{} / {}\u{2069}",
                format_number(&a["rx_speed"], "rate"),
                format_number(&a["tx_speed"], "rate")
            )
        };
        for (what, x, y) in [
            (
                t("DNS setting", "تنظیم DNS"),
                health::dns_sources(b, t),
                health::dns_sources(a, t),
            ),
            (
                t("Automatic IPv4 (DHCP)", "IPv4 خودکار (DHCP)"),
                yes_no(&b["dhcp"], t),
                yes_no(&a["dhcp"], t),
            ),
            (
                t("Packet size (MTU)", "اندازهٔ بسته (MTU)"),
                size(b),
                size(a),
            ),
            (t("Metric", "متریک"), metrics(b, t), metrics(a, t)),
            (t("Link speed", "سرعت لینک"), speed(b), speed(a)),
        ] {
            if x != y {
                add(what, was(x, y), false);
            }
        }
        if a["up"] == true {
            counters.push(row(
                "",
                format!(
                    "{} · {}",
                    name(a),
                    t("Traffic since then", "ترافیک از آن زمان")
                ),
                since(b, a, t),
                vec![],
            ));
        }
    }
    for b in old
        .iter()
        .filter(|b| !new.iter().any(|a| a["id"] == b["id"]))
    {
        changed.push(row(
            "",
            name(b),
            t("No longer listed.", "دیگر در فهرست نیست."),
            vec![],
        ));
    }
    let (p, q) = (&before["profile"], &now["profile"]);
    if p["id"] != q["id"] {
        let none = || t("none", "هیچ‌کدام");
        let of = |snapshot, id| names(snapshot, id).map_or_else(none, str::to_owned);
        changed.push(row(
            "",
            t("Preferred connection", "اتصال ترجیحی"),
            was(of(before, &p["id"]), of(now, &q["id"])),
            vec![],
        ));
    }
    for (key, en, fa, words) in [
        ("level", "Internet state", "وضعیت اینترنت", words::LEVELS),
        ("cost", "Connection cost", "نوع مصرف", words::COSTS),
    ] {
        if !p.is_null() && !q.is_null() && p[key] != q[key] {
            changed.push(row(
                "",
                t(en, fa),
                was(word(&p[key], words, t), word(&q[key], words, t)),
                vec![],
            ));
        }
    }
    (changed, counters)
}

/// Counters only grow. A smaller number means that Windows or the driver started again.
fn since(before: &Value, now: &Value, t: Text) -> String {
    let diff = |key: &str| {
        let (a, b) = (before[key].as_u64()?, now[key].as_u64()?);
        Some(b.checked_sub(a))
    };
    let keys = [
        "rx_bytes",
        "tx_bytes",
        "rx_errors",
        "tx_errors",
        "rx_drops",
        "tx_drops",
    ];
    let Some(all) = keys.iter().map(|k| diff(k)).collect::<Option<Vec<_>>>() else {
        return facts::unknown(t);
    };
    let Some(n) = all.into_iter().collect::<Option<Vec<_>>>() else {
        return t(
            "The counters started again in between, so there is no difference to show.",
            "شمارنده‌ها در این میان از نو شروع شده‌اند و تفاوتی برای نمایش نیست.",
        );
    };
    let bytes = |n: u64| format!("\u{2066}{}\u{2069}", format_number(&json!(n), "bytes"));
    let (errors, drops) = (n[2].saturating_add(n[3]), n[4].saturating_add(n[5]));
    t(
        &format!(
            "Received {}, sent {}. Errors: {errors}. Discarded packets: {drops}.",
            bytes(n[0]),
            bytes(n[1])
        ),
        &format!(
            "دریافت {}، ارسال {}. خطا: {errors}. بستهٔ کنار گذاشته‌شده: {drops}.",
            bytes(n[0]),
            bytes(n[1])
        ),
    )
}

impl App {
    pub(super) fn net_report_action(&mut self, action: &str) -> Result<(), String> {
        if action != "forget" {
            self.refresh_network_status();
        }
        self.net.tab = 5;
        match action {
            "report" => {
                self.net.panel = Panel::Preview;
                self.focus = "net-preview".into();
            }
            "remember" => {
                if self.net.adapters.is_empty() {
                    return Err(
                        "3: No network adapter could be read, so there is nothing to remember."
                            .into(),
                    );
                }
                self.net.panel = Panel::Closed;
                self.net.kept = Some(Kept {
                    clock: self.net.clock.clone(),
                    data: self.net.snapshot(),
                });
                self.focus = "net-remember".into();
            }
            "compare" => {
                if self.net.kept.is_none() {
                    return Err("2: Remember a network state first.".into());
                }
                self.net.panel = Panel::Changes;
                self.focus = "net-changes".into();
            }
            _ => {
                self.net.panel = Panel::Closed;
                self.net.kept = None;
                self.focus = "net-remember".into();
            }
        }
        Ok(())
    }

    /// Also shown when the selected adapter is gone, because that is a change worth comparing.
    pub(super) fn net_report(&self, a: Option<&Value>) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let keep = t("Remember this state", "به‌خاطر سپردن وضعیت");
        let memory = match &self.net.kept {
            None => row(
                "net-remember",
                t("Compare with a later state", "مقایسه با وضعیت بعدی"),
                t(
                    "Keeps the current state in memory until you forget it or close RustDeck.",
                    "وضعیت فعلی را تا زمانی که آن را فراموش کنید یا برنامه را ببندید در حافظه نگه می‌دارد.",
                ),
                vec![btn("net:remember", keep)],
            ),
            Some(kept) => row(
                "net-remember",
                t(
                    &format!("Remembered at {}", kept.clock),
                    &format!("وضعیت ساعت {} به خاطر سپرده شد", kept.clock),
                ),
                t(
                    "Change something, for example the cable or the network, then compare.",
                    "چیزی مانند کابل یا شبکه را عوض کنید و سپس مقایسه کنید.",
                ),
                vec![
                    btn("net:compare", t("Compare", "مقایسه")),
                    btn("net:remember", t("Remember again", "به‌خاطر سپردن دوباره")),
                    btn("net:forget", t("Forget", "فراموش کردن")),
                ],
            ),
        };
        let mut cards = vec![group(
            t("Report and comparison", "گزارش و مقایسه"),
            vec![
                memory,
                row(
                    "net-report",
                    t("Report for support", "گزارش برای پشتیبانی"),
                    t(
                        "Contains states, counts and versions only. Names, addresses and identifiers stay out. You read it before copying, and nothing is sent.",
                        "فقط وضعیت‌ها، تعدادها و نسخه‌ها را دارد. نام‌ها، نشانی‌ها و شناسه‌ها در آن نیستند. پیش از کپی آن را می‌خوانید و چیزی فرستاده نمی‌شود.",
                    ),
                    vec![btn("net:report", t("Preview report", "پیش‌نمایش گزارش"))],
                ),
            ],
        )];
        match (self.net.panel, &self.net.kept, a) {
            (Panel::Preview, _, Some(a)) => {
                let reading = self.net_reading(a);
                let build = self.info.get("build").and_then(|v| v.as_ref().ok());
                let found = health::findings(&reading, t);
                let text = redacted(&reading, &found, build.map(String::as_str), t);
                cards.push(group(
                    t("Report preview", "پیش‌نمایش گزارش"),
                    vec![row(
                        "net-preview",
                        t("This is the whole text", "این متن کامل است"),
                        &text,
                        vec![json!({"label":t("Copy report","کپی گزارش"),"copy":text})],
                    )],
                ));
            }
            (Panel::Changes, Some(kept), _) => {
                let (mut rows, counters) = changes(&kept.data, &self.net.snapshot(), t);
                if rows.is_empty() {
                    rows.push(row(
                        "",
                        t("Nothing else changed", "چیز دیگری تغییر نکرده است"),
                        t(
                            "Adapters, addresses, gateways, DNS and link speed are the same.",
                            "آداپتورها، نشانی‌ها، دروازه‌ها، DNS و سرعت لینک یکسان‌اند.",
                        ),
                        vec![],
                    ));
                }
                rows.extend(counters);
                rows[0]["id"] = json!("net-changes");
                cards.push(group(
                    t(
                        &format!("Changes since {}", kept.clock),
                        &format!("تغییرات از ساعت {}", kept.clock),
                    ),
                    rows,
                ));
            }
            _ => {}
        }
        cards
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn en(a: &str, _: &str) -> String {
        a.to_owned()
    }
    fn fa(_: &str, b: &str) -> String {
        b.to_owned()
    }
    fn adapter(id: &str, name: &str) -> Value {
        let mut a = json!({
            "id":id,"name":name,"description":"Example Family Controller","index":987_654,"mac":"00:00:5E:00:53:0A",
            "up":true,"admin":"up","media":"connected","oper":"up","kind":"Ethernet","class":"physical",
            "ipv4":["192.0.2.10/24"],"ipv6":["2001:db8::10/64"],"gateway":["192.0.2.1"],"dns":["192.0.2.53"],
            "prefixes":["192.0.2.0/24"],"suffixes":["office.example"],"dns_suffix":"office.example"
        });
        a["addresses"] = json!([
            {"address":"192.0.2.10/24","family":4,"origin":"dhcp","state":"preferred","valid":3600,"preferred":1800},
            {"address":"2001:db8::10/64","family":6,"origin":"temporary","state":"preferred","valid":3600,"preferred":1800}
        ]);
        a["routes"] = json!([{"family":4,"gateway":"192.0.2.1","metric":25}]);
        a["dns_settings"] = json!({"id":id,
            "ipv4":{"source":"manual","servers":["192.0.2.53"],"profile":[],"suffix":"office.example","search":["lab.example"],
                "encryption":[{"server":"192.0.2.53","mode":"template","template":"https://doh.example/dns-query","fallback":false}]},
            "ipv6":{"source":"automatic","servers":[],"profile":[],"suffix":"","search":[],"encryption":[]}});
        for (key, value) in [
            ("dhcp", json!(true)),
            ("dhcp_server", json!("192.0.2.1")),
            ("metric", json!(25)),
            ("metric6", json!(35)),
            ("auto_metric", json!(true)),
            ("auto_metric6", json!(false)),
            ("mtu4", json!(1500)),
            ("rx_speed", json!(1_000_000_000)),
            ("tx_speed", json!(1_000_000_000)),
            ("rx_bytes", json!(5_000_000)),
            ("tx_bytes", json!(1_000_000)),
            ("rx_packets", json!(10_000)),
            ("tx_packets", json!(10_000)),
            ("rx_errors", json!(20)),
            ("tx_errors", json!(0)),
            ("rx_drops", json!(0)),
            ("tx_drops", json!(0)),
        ] {
            a[key] = value;
        }
        a
    }
    fn profile(id: &str) -> Value {
        json!({"id":id,"level":"internet","cost":"unrestricted","roaming":false,"authentication":"WPA3-SAE","encryption":"CCMP"})
    }
    fn report(all: &[Value], profile: &Value, build: Option<&str>, t: Text) -> String {
        let r = Reading {
            adapter: &all[0],
            all,
            profile,
            age: 0,
        };
        redacted(&r, &health::findings(&r, t), build, t)
    }
    /// Replaces every text of a snapshot, also the ones nobody expects to be private.
    fn poison(v: &mut Value, n: &mut u32) {
        match v {
            Value::String(s) => {
                *n += 1;
                *s = format!("LEAK{n}");
            }
            Value::Array(rows) => rows.iter_mut().for_each(|v| poison(v, n)),
            Value::Object(map) => map.values_mut().for_each(|v| poison(v, n)),
            _ => {}
        }
    }

    #[test]
    fn the_report_carries_states_and_counts_but_no_identity() {
        let all = [adapter(
            "c688c2e9-a187-4dab-a91d-94bc2e59cd2b",
            "Office LAN",
        )];
        let text = report(
            &all,
            &profile("c688c2e9-a187-4dab-a91d-94bc2e59cd2b"),
            Some("10.0.26100.1742"),
            &en,
        );
        for expected in [
            "Windows: 10.0.26100.1742",
            "Selected adapter: Ethernet, hardware, Connected",
            "IPv4 addresses: 1 (automatic (DHCP) 1; in use 1)",
            "DNS servers: 1 (IPv4 set by hand · IPv6 automatic)",
            "Encrypted DNS servers: 1",
            "Metric: IPv4 25 (automatic), IPv6 35 (set by hand)",
            "Packets with errors: received 0.20%, sent 0%",
            "Internet state in Windows: internet access",
            "- DNS was set by hand (for information)",
        ] {
            assert!(text.contains(expected), "{expected}\n{text}");
        }
        let persian = report(
            &all,
            &profile("c688c2e9-a187-4dab-a91d-94bc2e59cd2b"),
            None,
            &fa,
        );
        for text in [&text, &persian] {
            for private in [
                "Office", "office", "Example", "example", "c688c2e9", "192.0", "2001:", "00:00:5E",
                "987654", "WPA3", "https",
            ] {
                assert!(!text.contains(private), "{private}\n{text}");
            }
        }
    }
    #[test]
    fn generic_network_type_does_not_repeat_the_local_adapter_name() {
        for (kind, label) in [("Wi-Fi", "Wireless LAN"), ("Ethernet", "Wired LAN")] {
            let mut a = adapter("one", kind);
            a["kind"] = json!(kind);
            let text = report(&[a], &profile("one"), None, &en);
            assert!(text.contains(label));
            assert!(!text.contains(kind));
        }
    }
    #[test]
    fn no_text_of_a_snapshot_can_reach_the_report() {
        let mut all = json!([adapter("one", "a"), adapter("two", "b")]);
        let mut p = profile("one");
        let mut n = 0;
        poison(&mut all, &mut n);
        poison(&mut p, &mut n);
        assert!(n > 60);
        p["id"] = all[0]["id"].clone();
        let all = all.as_array().unwrap();
        for t in [&en as Text, &fa as Text] {
            let text = report(all, &p, Some("LEAK build"), t);
            assert!(!text.contains("LEAK"), "{text}");
        }
        assert!(report(all, &p, None, &en).contains("other"));
    }

    #[test]
    fn a_comparison_names_changes_in_plain_words() {
        let before = json!({"adapters":[adapter("one", "Ethernet"), adapter("two", "Wi-Fi")],"profile":profile("one")});
        let (changed, counters) = changes(&before, &before, &en);
        assert!(changed.is_empty());
        assert!(
            counters[0]["sub"]
                .as_str()
                .unwrap()
                .contains("Errors: 0. Discarded packets: 0.")
        );

        let mut now = before.clone();
        let a = &mut now["adapters"][0];
        a["ipv4"] = json!(["192.0.2.44/24"]);
        a["dns_settings"]["ipv4"]["source"] = json!("automatic");
        a["rx_bytes"] = json!(5_000_000 + 2 * 1_048_576);
        a["rx_errors"] = json!(23);
        now["adapters"][1]["up"] = json!(false);
        now["adapters"][1]["media"] = json!("disconnected");
        now["profile"] = json!({"id":"one","level":"local","cost":"unrestricted"});
        let (changed, counters) = changes(&before, &now, &en);
        let text: Vec<_> = changed
            .iter()
            .map(|r| {
                format!(
                    "{} | {}",
                    r["title"].as_str().unwrap(),
                    r["sub"].as_str().unwrap()
                )
            })
            .collect();
        assert_eq!(
            text,
            [
                "Ethernet · New address | 192.0.2.44/24",
                "Ethernet · Address gone | 192.0.2.10/24",
                "Ethernet · DNS setting | Was IPv4 set by hand · IPv6 automatic, now automatic.",
                "Wi-Fi · State | Was Connected, now Disconnected.",
                "Internet state | Was internet access, now local network only.",
            ]
        );
        assert_eq!(counters.len(), 1);
        let since = counters[0]["sub"].as_str().unwrap();
        assert!(
            since.contains("2.00 MiB") && since.contains("Errors: 3."),
            "{since}"
        );
    }
    #[test]
    fn restarted_counters_and_other_adapters_are_not_subtracted() {
        let a = adapter("one", "Ethernet");
        let mut b = a.clone();
        b["tx_bytes"] = json!(5);
        assert!(since(&a, &b, &en).contains("started again"));
        b["tx_bytes"] = Value::Null;
        assert_eq!(since(&a, &b, &en), facts::unknown(&en));
        let (before, now) = (
            json!({"adapters":[a],"profile":null}),
            json!({"adapters":[adapter("two", "Ethernet")],"profile":profile("two")}),
        );
        let (changed, counters) = changes(&before, &now, &en);
        let text: Vec<_> = changed.iter().map(|r| r["sub"].as_str().unwrap()).collect();
        assert_eq!(
            text,
            [
                "New adapter.",
                "No longer listed.",
                "Was none, now Ethernet."
            ]
        );
        assert!(counters.is_empty());
    }
}
