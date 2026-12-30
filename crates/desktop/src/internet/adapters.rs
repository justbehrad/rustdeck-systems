//! Addresses, DNS settings and hardware details of the selected adapter. Display only.
use super::{
    facts::{self, State, Text},
    format_number, health,
    words::{self, duration, word, yes_no},
};
use crate::{
    pages::{group, row},
    state::App,
};
use serde_json::{Value, json};

/// A computer can hold many temporary addresses. The rest is counted, not dropped silently.
const SHOWN: usize = 12;

/// "IPv4 · automatic (DHCP) · in use · valid for 23 h"
fn address_title(row: &Value, t: Text) -> String {
    let mut parts = vec![
        if row["family"] == 4 { "IPv4" } else { "IPv6" }.to_owned(),
        word(&row["origin"], words::ORIGINS, t),
        word(&row["state"], words::ADDRESS_STATES, t),
    ];
    if row["valid"].is_u64() {
        let rest = duration(&row["valid"], t);
        parts.push(if row["valid"] == 0 {
            rest
        } else {
            t(&format!("valid for {rest}"), &format!("معتبر تا {rest}"))
        });
    }
    parts.join(" · ")
}

/// One line for each server with an encryption setting.
fn encryption_lines(a: &Value, t: Text) -> Vec<String> {
    let rows = ["ipv4", "ipv6"]
        .iter()
        .filter_map(|half| a["dns_settings"][*half]["encryption"].as_array())
        .flatten();
    rows.filter(|r| r["mode"] != "off")
        .map(|r| {
            let server = r["server"].as_str().unwrap_or("—");
            let how = match r["template"].as_str() {
                Some(template) => template.to_owned(),
                None => t("template chosen by Windows", "الگوی انتخابی ویندوز"),
            };
            let plain = if r["fallback"] == true {
                t(
                    "may fall back to unencrypted",
                    "امکان بازگشت به حالت بدون رمز",
                )
            } else {
                t("encrypted only", "فقط رمزگذاری‌شده")
            };
            format!("{server}  {how}  ({plain})")
        })
        .collect()
}

impl App {
    pub(super) fn net_adapter(&self, a: &Value) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let list = |k: &str| match a[k].as_array() {
            None => facts::unknown(t),
            Some(_) => {
                let v = facts::list(a, k).join("\n");
                if v.is_empty() { "—".to_string() } else { v }
            }
        };
        let mut addr = vec![];
        let rows = a["addresses"].as_array().map(Vec::as_slice);
        for (i, item) in rows.unwrap_or_default().iter().take(SHOWN).enumerate() {
            addr.push(self.net_value(
                &format!("address-{i}"),
                address_title(item, t),
                item["address"].as_str().unwrap_or("—").into(),
            ))
        }
        match rows {
            Some(rows) if rows.len() > SHOWN => {
                let rest = rows.len() - SHOWN;
                addr.push(row(
                    "address-rest",
                    t("More addresses", "نشانی‌های بیشتر"),
                    t(
                        &format!("{rest} more are not shown."),
                        &format!("{rest} نشانی دیگر نمایش داده نشده است."),
                    ),
                    vec![],
                ));
            }
            Some([]) => addr.push(row(
                "address-none",
                t("IP addresses", "نشانی‌های IP"),
                t("None", "ندارد"),
                vec![],
            )),
            None => addr.push(row(
                "address-none",
                t("IP addresses", "نشانی‌های IP"),
                facts::unknown(t),
                vec![],
            )),
            _ => {}
        }
        for (key, en, fa) in [
            ("gateway", "Default gateways", "دروازه‌های پیش‌فرض"),
            (
                "prefixes",
                "Networks reached directly",
                "شبکه‌هایی که مستقیم در دسترس‌اند",
            ),
        ] {
            let text = if key == "prefixes" && a[key].is_array() {
                let v = facts::networks(a).join(
                    "
",
                );
                if v.is_empty() { "—".to_owned() } else { v }
            } else {
                list(key)
            };
            addr.push(self.net_value(key, t(en, fa), text))
        }
        addr.push(row(
            "dhcp",
            t(
                "Automatic IPv4 assignment (DHCP)",
                "تخصیص خودکار IPv4 با DHCP",
            ),
            yes_no(&a["dhcp"], t),
            vec![],
        ));
        if let Some(server) = a["dhcp_server"].as_str().filter(|s| !s.is_empty()) {
            addr.push(self.net_value("server", t("DHCP server", "سرور DHCP"), server.to_string()))
        }
        vec![
            group(t("Addresses", "نشانی‌ها"), addr),
            group(
                t("DNS settings of this adapter", "تنظیمات DNS این آداپتور"),
                self.net_dns(a, list("dns"), list("suffixes")),
            ),
            group(t("Hardware details", "جزئیات سخت‌افزار"), self.net_device(a)),
        ]
    }

    fn net_dns(&self, a: &Value, servers: String, suffixes: String) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let mut rows = vec![self.net_value(
            "dns",
            format!(
                "{} · {}",
                t("DNS servers in use", "سرورهای DNS در حال استفاده"),
                health::dns_sources(a, t)
            ),
            servers,
        )];
        let settings = &a["dns_settings"];
        if settings.is_object() {
            let lines = encryption_lines(a, t);
            rows.push(if lines.is_empty() {
                row(
                    "doh",
                    t("Encrypted DNS (HTTPS)", "DNS رمزگذاری‌شده (HTTPS)"),
                    if ["ipv4", "ipv6"]
                        .iter()
                        .all(|half| settings[*half]["encryption"].is_array())
                    {
                        t(
                            "No encryption is set for this adapter.",
                            "برای این آداپتور رمزگذاری تنظیم نشده است.",
                        )
                    } else {
                        facts::unknown(t)
                    },
                    vec![],
                )
            } else {
                self.net_value(
                    "doh",
                    t("Encrypted DNS (HTTPS)", "DNS رمزگذاری‌شده (HTTPS)"),
                    lines.join("\n"),
                )
            });
            // The registration switches belong to the adapter, Windows returns them with IPv4.
            rows.push(row(
                "dns-register",
                t(
                    "Register addresses in the DNS of the network",
                    "ثبت نشانی‌ها در DNS شبکه",
                ),
                yes_no(&settings["ipv4"]["register"], t),
                vec![],
            ));
        } else {
            rows.push(row(
                "doh",
                t("DNS settings", "تنظیمات DNS"),
                a["dns_error"]
                    .as_str()
                    .map_or_else(|| facts::unknown(t), |e| self.local_error(e)),
                vec![],
            ));
        }
        rows.push(self.net_value("suffixes", t("DNS suffixes", "پسوندهای DNS"), suffixes));
        let page = match a["kind"].as_str() {
            Some("Wi-Fi") => "network-wifi",
            Some("Ethernet") => "network-ethernet",
            _ => "network-advancedsettings",
        };
        rows.push(row(
            "dns-change",
            t("Change DNS", "تغییر DNS"),
            t(
                "Windows needs administrator rights for this, which RustDeck never asks for, so the change is made in Windows Settings.",
                "ویندوز برای این کار دسترسی مدیر می‌خواهد که RustDeck هرگز درخواست نمی‌کند، پس تغییر در تنظیمات ویندوز انجام می‌شود.",
            ),
            vec![json!({"a":format!("open:{page}"),"label":t("Open in Windows","باز کردن در ویندوز"),"external":true})],
        ));
        rows
    }

    fn net_device(&self, a: &Value) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let mut device = vec![
            row("state", t("State", "وضعیت"), State::of(a).text(t), vec![]),
            row(
                "class",
                t("Connection type", "نوع اتصال"),
                format!(
                    "{} · {}",
                    a["kind"].as_str().unwrap_or("—"),
                    word(&a["class"], words::CLASSES, t)
                ),
                vec![],
            ),
            self.net_value(
                "link",
                t(
                    "Link speed • receive / transmit",
                    "سرعت لینک • دریافت و ارسال",
                ),
                format!(
                    "{} / {}",
                    format_number(&a["rx_speed"], "rate"),
                    format_number(&a["tx_speed"], "rate")
                ),
            ),
        ];
        if let Some(size) = facts::mtu_text(a) {
            device.push(self.net_value(
                "mtu",
                t("Largest packet (MTU), bytes", "بزرگ‌ترین بسته (MTU)، بایت"),
                size,
            ));
        }
        let automatic = |key: &str| match a[key].as_bool() {
            Some(true) => t(" · automatic", " · خودکار"),
            Some(false) => t(" · set by hand", " · دستی"),
            None => String::new(),
        };
        for (k, name) in [
            ("mac", t("Physical address", "نشانی فیزیکی")),
            (
                "metric",
                t("IPv4 interface metric", "اولویت رابط IPv4") + &automatic("auto_metric"),
            ),
            (
                "metric6",
                t("IPv6 interface metric", "اولویت رابط IPv6") + &automatic("auto_metric6"),
            ),
            ("index", t("Interface index", "شماره رابط")),
        ] {
            if !a[k].is_null() && a[k] != "" {
                device.push(
                    self.net_value(
                        k,
                        name,
                        a[k].as_str()
                            .map(String::from)
                            .unwrap_or_else(|| a[k].to_string()),
                    ),
                )
            }
        }
        device.push(self.net_link("network-advancedsettings"));
        device
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_address_says_where_it_comes_from_and_how_long_it_lasts() {
        let en: Text = &|a, _| a.to_owned();
        let mut a = json!({"family":4,"origin":"dhcp","state":"preferred","valid":86_400});
        assert_eq!(
            address_title(&a, en),
            "IPv4 · automatic (DHCP) · in use · valid for 24 h"
        );
        a["valid"] = json!("forever");
        a["origin"] = json!("manual");
        assert_eq!(address_title(&a, en), "IPv4 · set by hand · in use");
        a["valid"] = json!(0);
        a["state"] = Value::Null;
        assert!(address_title(&a, en).ends_with("Not reported by Windows · expired"));
    }
    #[test]
    fn encryption_shows_the_server_and_a_possible_fallback() {
        let en: Text = &|a, _| a.to_owned();
        let one = json!({"server":"192.0.2.53","mode":"template","template":"https://doh.example/dns-query","fallback":true});
        let two =
            json!({"server":"2001:db8::53","mode":"automatic","template":null,"fallback":false});
        let off = json!({"server":"192.0.2.54","mode":"off","template":null,"fallback":false});
        let a =
            json!({"dns_settings":{"ipv4":{"encryption":[one, off]},"ipv6":{"encryption":[two]}}});
        assert_eq!(
            encryption_lines(&a, en),
            [
                "192.0.2.53  https://doh.example/dns-query  (may fall back to unencrypted)",
                "2001:db8::53  template chosen by Windows  (encrypted only)",
            ]
        );
        assert!(encryption_lines(&json!({"dns_settings":null}), en).is_empty());
    }
}
