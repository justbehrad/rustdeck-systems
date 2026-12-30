//! The connection Windows prefers, its cost and quick links. Reads a local snapshot only.
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::{Value, json};

impl App {
    pub(super) fn net_overview(&self) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        let mut cards = Vec::new();
        let p = &self.net.profile;
        let (level, desc) = match p["level"].as_str().unwrap_or("") {
            "internet" => (
                t("Internet access", "دسترسی به اینترنت"),
                t(
                    "Windows reports internet access on this connection.",
                    "ویندوز دسترسی به اینترنت را برای این اتصال گزارش می‌کند.",
                ),
            ),
            "local" => (
                t("Local network only", "فقط شبکه محلی"),
                t(
                    "Check the router and gateway, then run a connection test.",
                    "روتر و دروازه را بررسی کنید و آزمون اتصال را اجرا کنید.",
                ),
            ),
            "constrained" => (
                t("Limited access", "اتصال محدود"),
                t(
                    "This network may require sign-in.",
                    "ممکن است شبکه نیاز به ورود داشته باشد.",
                ),
            ),
            "none" => (
                t("Offline", "قطع اتصال"),
                t(
                    "Check Wi-Fi or reconnect the cable.",
                    "وای‌فای یا کابل شبکه را بررسی کنید.",
                ),
            ),
            _ => (
                t("No preferred connection", "اتصال پیش‌فرض موجود نیست"),
                t(
                    "Check adapter status for local connections.",
                    "وضعیت آداپتورهای محلی را بررسی کنید.",
                ),
            ),
        };
        let head = self.net.adapters.iter().find(|a| a["id"] == p["id"]);
        let kind = self
            .info
            .get("network")
            .and_then(|v| v.as_ref().ok())
            .map(String::as_str)
            .unwrap_or("—");
        cards.push(json!({"special":"connection","title":level,"sub":desc,"kind":kind,"name":head.and_then(|a|a["name"].as_str()).unwrap_or("—"),"signal":p["signal"],"online":p["level"]=="internet"}));
        let mut lines = vec![];
        let cost = match p["cost"].as_str().unwrap_or("") {
            "unrestricted" => t("Unrestricted", "نامحدود"),
            "fixed" => t("Fixed allowance", "حجم مشخص"),
            "variable" => t("Usage based", "بر اساس مصرف"),
            _ => t("Unavailable", "در دسترس نیست"),
        };
        lines.push(row(
            "cost",
            t("Connection cost", "نوع مصرف"),
            cost,
            vec![btn("net:2", t("View traffic", "نمایش ترافیک"))],
        ));
        if let Some(auth) = p["authentication"].as_str() {
            lines.push(row(
                "auth",
                t("Authentication & encryption", "احراز هویت و رمزگذاری"),
                format!("{auth}   ·   {}", p["encryption"].as_str().unwrap_or("—")),
                vec![],
            ))
        }
        if p["roaming"].is_boolean() {
            lines.push(row(
                "roaming",
                t("Roaming", "رومینگ"),
                self.yes_no(&p["roaming"]),
                vec![],
            ));
        }
        if p["background_restricted"].is_boolean() {
            lines.push(row(
                "restricted",
                t("Background data restricted", "محدودیت داده پس‌زمینه"),
                self.yes_no(&p["background_restricted"]),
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
        cards.push(group(t("Current connection", "اتصال فعلی"), lines));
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
}
