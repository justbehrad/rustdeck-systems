//! Addresses and hardware details of the selected adapter.
use super::format_number;
use crate::{
    pages::{group, row},
    state::App,
};
use serde_json::Value;

impl App {
    pub(super) fn net_adapter(&self, a: &Value) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        let mut cards = Vec::new();
        let list = |k: &str| {
            let v = a[k]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            if v.is_empty() { "—".to_string() } else { v }
        };
        let mut addr = vec![];
        for (key, en, fa) in [
            ("ipv4", "IPv4 addresses", "نشانی‌های IPv4"),
            ("ipv6", "IPv6 addresses", "نشانی‌های IPv6"),
            ("gateway", "Default gateways", "دروازه‌های پیش‌فرض"),
            ("dns", "DNS servers", "سرورهای DNS"),
        ] {
            addr.push(self.net_value(key, t(en, fa), list(key)))
        }
        addr.push(row(
            "dhcp",
            t(
                "Automatic IPv4 assignment (DHCP)",
                "تخصیص خودکار IPv4 با DHCP",
            ),
            self.yes_no(&a["dhcp"]),
            vec![],
        ));
        if let Some(server) = a["dhcp_server"].as_str().filter(|s| !s.is_empty()) {
            addr.push(self.net_value("server", t("DHCP server", "سرور DHCP"), server.to_string()))
        }
        cards.push(group(t("Addressing & DNS", "آدرس‌دهی و DNS"), addr));
        let mut device = vec![
            self.net_value(
                "kind",
                t("Adapter type", "نوع آداپتور"),
                a["kind"].as_str().unwrap_or("—").into(),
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
        for (k, name) in [
            ("mac", t("Physical address", "نشانی فیزیکی")),
            ("mtu", "MTU".into()),
            ("metric", t("IPv4 interface metric", "اولویت رابط IPv4")),
            ("metric6", t("IPv6 interface metric", "اولویت رابط IPv6")),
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
        cards.push(group(t("Hardware details", "جزئیات سخت‌افزار"), device));
        cards
    }
}
