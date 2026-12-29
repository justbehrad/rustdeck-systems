//! The connection Windows prefers, why it is shown, and what the snapshot says about it.
use super::{
    facts::{self, State, Text, Why},
    format_number, health, report,
    words::{self, word, yes_no},
};
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::{Value, json};

/// Headline, explanation and color role for the state of the preferred connection.
/// A failed reading, no preferred connection and an unknown level are three different answers.
fn connection(profile: &Value, failed: bool, t: Text) -> (String, String, &'static str) {
    if failed {
        return (
            t("Connection state unavailable", "وضعیت اتصال در دسترس نیست"),
            t(
                "Windows did not answer. Refresh to try again.",
                "ویندوز پاسخ نداد. برای تلاش دوباره تازه‌خوانی کنید.",
            ),
            "muted",
        );
    }
    match profile["level"].as_str() {
        Some("internet") => (
            t("Internet access", "دسترسی به اینترنت"),
            t(
                "Windows reports internet access on this connection.",
                "ویندوز دسترسی به اینترنت را برای این اتصال گزارش می‌کند.",
            ),
            "ok",
        ),
        Some("local") => (
            t("Local network only", "فقط شبکه محلی"),
            t(
                "Check the router and gateway, then run a connection test.",
                "روتر و دروازه را بررسی کنید و آزمون اتصال را اجرا کنید.",
            ),
            "warning",
        ),
        Some("constrained") => (
            t("Limited access", "اتصال محدود"),
            t(
                "This network may require sign-in.",
                "ممکن است شبکه نیاز به ورود داشته باشد.",
            ),
            "warning",
        ),
        Some("none") => (
            t("Offline", "قطع اتصال"),
            t(
                "Check Wi-Fi or reconnect the cable.",
                "وای‌فای یا کابل شبکه را بررسی کنید.",
            ),
            "warning",
        ),
        Some(_) => (
            t("Internet state unknown", "وضعیت اینترنت نامشخص است"),
            t(
                "Windows has a preferred connection but does not say what it reaches.",
                "ویندوز یک اتصال ترجیحی دارد، ولی نمی‌گوید به چه چیزی می‌رسد.",
            ),
            "muted",
        ),
        None => (
            t("No preferred connection", "اتصال پیش‌فرض موجود نیست"),
            t(
                "Check adapter status for local connections.",
                "وضعیت آداپتورهای محلی را بررسی کنید.",
            ),
            "warning",
        ),
    }
}

fn reason(why: Why, failed: bool, t: Text) -> String {
    match why {
        Why::Preferred => t(
            "Windows prefers it for the internet.",
            "ویندوز آن را برای اینترنت ترجیح می‌دهد.",
        ),
        _ if failed => t(
            "The preferred connection could not be read, so this is the first useful adapter.",
            "اتصال ترجیحی خوانده نشد، پس این نخستین آداپتور مفید است.",
        ),
        Why::Gateway => t(
            "Windows names no preferred connection. This is the first active adapter with a gateway.",
            "ویندوز اتصال ترجیحی اعلام نکرده است. این نخستین آداپتور فعال با دروازه است.",
        ),
        Why::Active => t(
            "Windows names no preferred connection. This is the first active adapter, without a gateway.",
            "ویندوز اتصال ترجیحی اعلام نکرده است. این نخستین آداپتور فعال و بدون دروازه است.",
        ),
        Why::Idle => t(
            "No adapter is connected. This is the first one Windows lists.",
            "هیچ آداپتوری وصل نیست. این نخستین مورد در فهرست ویندوز است.",
        ),
    }
}

/// IP versions that reach beyond this link.
fn versions(a: &Value, t: Text) -> String {
    let rows = |family| facts::routable(a, family).map(|rows| !rows.is_empty());
    match (rows(4), rows(6)) {
        (Some(true), Some(true)) => t("IPv4 and IPv6", "IPv4 و IPv6"),
        (Some(true), Some(false)) => t("IPv4 only", "فقط IPv4"),
        (Some(false), Some(true)) => t("IPv6 only", "فقط IPv6"),
        (Some(false), Some(false)) => t(
            "No address beyond this link",
            "بدون نشانی فراتر از این لینک",
        ),
        _ => facts::unknown(t),
    }
}

impl App {
    /// The adapter of the overview with the reason for the choice.
    pub(super) fn net_chosen(&self) -> Option<(&Value, Why)> {
        facts::chosen(&self.net.adapters, &self.net.profile)
    }

    /// What Windows itself says about the internet, with the connection it speaks about.
    pub(super) fn net_level(&self) -> String {
        let t: Text = &|a, b| self.t(a, b);
        let p = &self.net.profile;
        if self.net.profile_fail.is_some() || p["level"] == "unknown" {
            return t(
                "Windows does not say whether the internet is reachable.",
                "ویندوز نمی‌گوید اینترنت در دسترس است یا نه.",
            );
        }
        if p.is_null() {
            return t(
                "Windows names no preferred internet connection.",
                "ویندوز هیچ اتصال ترجیحی برای اینترنت اعلام نکرده است.",
            );
        }
        let name = self.net.adapters.iter().find(|a| a["id"] == p["id"]);
        let name = name.and_then(|a| a["name"].as_str()).unwrap_or("—");
        let level = word(&p["level"], words::LEVELS, t);
        t(
            &format!("Windows reports for {name}: {level}."),
            &format!("گزارش ویندوز برای \u{2068}{name}\u{2069}: {level}."),
        )
    }

    pub(super) fn net_overview(&self) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let p = &self.net.profile;
        let failed = self.net.profile_fail.is_some();
        let (title, sub, tone) = connection(p, failed, t);
        let kind = self
            .info
            .get("network")
            .and_then(|v| v.as_ref().ok())
            .map(String::as_str)
            .unwrap_or("—");
        let head = self.net.adapters.iter().find(|a| a["id"] == p["id"]);
        let mut cards = vec![
            json!({"special":"connection","title":title,"sub":sub,"kind":kind,"name":head.and_then(|a|a["name"].as_str()).unwrap_or("—"),"signal":p["signal"],"online":p["level"]=="internet","tone":tone}),
        ];
        match self.net_chosen() {
            Some((a, why)) => cards.extend(self.net_chosen_cards(a, why, failed)),
            None => cards.push(group(
                t("Current connection", "اتصال فعلی"),
                vec![match &self.net.fail {
                    Some(e) => row(
                        "failure",
                        t("Adapters could not be read", "آداپتورها خوانده نشدند"),
                        self.local_error(e),
                        vec![btn("net:reload", t("Retry", "تلاش مجدد"))],
                    ),
                    None => row(
                        "failure",
                        t("No network adapter", "آداپتور شبکه وجود ندارد"),
                        t(
                            "Windows lists no adapter on this computer.",
                            "ویندوز هیچ آداپتوری در این رایانه نشان نمی‌دهد.",
                        ),
                        vec![btn("net:reload", t("Check again", "بررسی دوباره"))],
                    ),
                }],
            )),
        }
        if p.is_object() {
            cards.push(group(
                t("Cost and security", "هزینه و امنیت"),
                self.net_cost(p),
            ));
        }
        cards.push(group(
            t("Quick access", "دسترسی سریع"),
            [
                "network-wifi",
                "network-ethernet",
                "network-vpn",
                "network-proxy",
                "network-mobilehotspot",
            ]
            .map(|id| self.net_link(id))
            .to_vec(),
        ));
        cards
    }

    fn net_chosen_cards(&self, a: &Value, why: Why, failed: bool) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let found = health::findings(&self.net_reading(a), t);
        let (summary, _) = health::summary(&found, t);
        let first: Vec<_> = found
            .iter()
            .filter(|f| f.level != health::Level::Note)
            .take(3)
            .map(|f| f.title.as_str())
            .collect();
        let state = State::of(a);
        let mut lines = vec![
            row(
                "chosen",
                a["name"].as_str().unwrap_or("—"),
                format!("{}. {}", state.text(t), reason(why, failed, t)),
                vec![btn("net:details", t("View details", "نمایش جزئیات"))],
            ),
            row(
                "health",
                summary,
                if first.is_empty() {
                    t(
                        "From a local reading. This does not verify internet access.",
                        "بر پایهٔ خوانش محلی. این نتیجه دسترسی به اینترنت را تأیید نمی‌کند.",
                    )
                } else {
                    first.join("\n")
                },
                vec![btn("net:health", t("View health", "نمایش عیب‌یابی"))],
            ),
        ];
        let mut cards = Vec::new();
        if state == State::Connected {
            let joined = |rows: Vec<String>| {
                if rows.is_empty() {
                    t("None", "ندارد")
                } else {
                    rows.join("\n")
                }
            };
            lines.push(row(
                "versions",
                t("IP versions in use", "نسخه‌های IP در حال استفاده"),
                versions(a, t),
                vec![],
            ));
            lines.push(self.net_value(
                "speed",
                t(
                    "Physical link speed, not download speed",
                    "سرعت فیزیکی لینک، نه سرعت دانلود",
                ),
                format!(
                    "↓ {}   ↑ {}",
                    format_number(&a["rx_speed"], "rate"),
                    format_number(&a["tx_speed"], "rate")
                ),
            ));
            let gateways = match a["gateway"].is_array() {
                true => joined(
                    facts::list(a, "gateway")
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                ),
                false => facts::unknown(t),
            };
            let servers = match facts::dns(a) {
                Some(rows) => joined(rows.iter().map(ToString::to_string).collect()),
                None => facts::unknown(t),
            };
            let technical = vec![
                self.net_value(
                    "gateway",
                    t("Default gateways", "دروازه‌های پیش‌فرض"),
                    gateways,
                ),
                self.net_value(
                    "dns",
                    format!(
                        "{} · {}",
                        t("DNS servers", "سرورهای DNS"),
                        health::dns_sources(a, t)
                    ),
                    servers,
                ),
                row(
                    "dhcp",
                    t(
                        "Automatic IPv4 assignment (DHCP)",
                        "تخصیص خودکار IPv4 با DHCP",
                    ),
                    yes_no(&a["dhcp"], t),
                    vec![],
                ),
                self.net_value(
                    "mtu",
                    t("Largest packet (MTU), bytes", "بزرگ‌ترین بسته (MTU)، بایت"),
                    facts::mtu(a).map_or_else(|| facts::unknown(t), |n| n.to_string()),
                ),
                row(
                    "metric",
                    t(
                        "Priority (metric), the lowest is used first",
                        "اولویت (متریک)، کمترین مقدار زودتر استفاده می‌شود",
                    ),
                    report::metrics(a, t),
                    vec![],
                ),
            ];
            cards.push(group(
                t("Addresses and routing", "نشانی‌ها و مسیریابی"),
                technical,
            ));
        }
        cards.insert(0, group(t("Current connection", "اتصال فعلی"), lines));
        cards
    }

    fn net_cost(&self, p: &Value) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let mut lines = vec![row(
            "cost",
            t("Connection cost", "نوع مصرف"),
            word(&p["cost"], words::COSTS, t),
            vec![btn("net:2", t("View traffic", "نمایش ترافیک"))],
        )];
        lines.push(row(
            "roaming",
            t("Roaming", "رومینگ"),
            yes_no(&p["roaming"], t),
            vec![],
        ));
        if let Some(auth) = p["authentication"].as_str() {
            lines.push(row(
                "auth",
                t("Authentication & encryption", "احراز هویت و رمزگذاری"),
                format!("{auth}   ·   {}", p["encryption"].as_str().unwrap_or("—")),
                vec![],
            ))
        }
        if p["background_restricted"].is_boolean() {
            lines.push(row(
                "restricted",
                t("Background data restricted", "محدودیت داده پس‌زمینه"),
                yes_no(&p["background_restricted"], t),
                vec![],
            ));
        }
        if p["near_limit"] == true || p["over_limit"] == true {
            lines.push(row(
                "limit",
                t("Data allowance", "سهمیه اینترنت"),
                if p["over_limit"] == true {
                    t("Over limit", "از سقف مصرف گذشته‌اید")
                } else {
                    t("Near limit", "نزدیک سقف مصرف هستید")
                },
                vec![],
            ))
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_absent_and_unknown_connections_read_differently() {
        let t: Text = &|a, _| a.to_owned();
        let text = |p: Value, failed| connection(&p, failed, t).0;
        let answers = [
            text(Value::Null, true),
            text(Value::Null, false),
            text(json!({"level":"unknown"}), false),
            text(json!({"level":"none"}), false),
            text(json!({"level":"internet"}), false),
        ];
        for (i, a) in answers.iter().enumerate() {
            assert!(answers.iter().skip(i + 1).all(|b| a != b), "{a}");
        }
        assert_eq!(connection(&json!({"level":"internet"}), false, t).2, "ok");
    }
    #[test]
    fn versions_count_only_addresses_beyond_the_link() {
        let t: Text = &|a, _| a.to_owned();
        let row = |ip: &str, family: u32| json!({"address":ip,"family":family,"state":"preferred"});
        let mut a = json!({"addresses":[row("169.254.1.1/16", 4), row("fe80::1/64", 6)]});
        assert_eq!(versions(&a, t), "No address beyond this link");
        a["addresses"][1] = row("2001:db8::1/64", 6);
        assert_eq!(versions(&a, t), "IPv6 only");
        a["addresses"][0] = row("192.0.2.1/24", 4);
        assert_eq!(versions(&a, t), "IPv4 and IPv6");
        assert_eq!(versions(&json!({}), t), facts::unknown(t));
    }
}
