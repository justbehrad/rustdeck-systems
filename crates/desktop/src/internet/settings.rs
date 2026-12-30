//! Direct network controls, Windows links and manual paths.
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::{Value, json};

impl App {
    pub(super) fn net_settings(&self) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        let mut cards = Vec::new();
        let local = catalog::entries()
            .iter()
            .filter(|e| e.category == "network" && e.kind == "direct")
            .map(|e| self.item(e.id, false))
            .collect();
        cards.push(group(t("Direct controls", "کنترل‌های مستقیم"), local));
        for (en, fa, ids) in [
            (
                "Connections",
                "اتصال‌ها",
                &[
                    "network-wifi",
                    "network-wifisettings",
                    "network-ethernet",
                    "network-cellular",
                    "network-dialup",
                    "network-airplanemode",
                ][..],
            ),
            (
                "Sharing & remote access",
                "اشتراک‌گذاری و دسترسی از راه دور",
                &[
                    "network-mobilehotspot",
                    "network-vpn",
                    "network-proxy",
                    "network-directaccess",
                ][..],
            ),
            (
                "Management",
                "مدیریت",
                &[
                    "network-status",
                    "network-advancedsettings",
                    "wifi-provisioning",
                ][..],
            ),
        ] {
            cards.push(group(
                t(en, fa),
                ids.iter().map(|id| self.net_link(id)).collect(),
            ))
        }
        let mut paths = Vec::new();
        for (en, fa, path, path_fa) in [
            (
                "DNS & encrypted DNS",
                "تنظیم DNS و DNS رمزگذاری شده",
                "Network & internet › Wi-Fi or Ethernet › Properties › DNS server assignment › Edit",
                "شبکه و اینترنت › وای‌فای یا اترنت › ویژگی‌ها › تخصیص DNS › ویرایش",
            ),
            (
                "IP assignment",
                "تخصیص IP",
                "Network & internet › Wi-Fi or Ethernet › Properties › IP assignment › Edit",
                "شبکه و اینترنت › وای‌فای یا اترنت › ویژگی‌ها › تخصیص IP › ویرایش",
            ),
            (
                "Metered connection",
                "اتصال محدود",
                "Network & internet › Wi-Fi or Ethernet › Properties › Metered connection",
                "شبکه و اینترنت › وای‌فای یا اترنت › ویژگی‌ها › اتصال محدود",
            ),
            (
                "Data limits & usage by app",
                "سقف مصرف و مصرف هر برنامه",
                "Network & internet › Advanced network settings › Data usage",
                "شبکه و اینترنت › تنظیمات پیشرفته شبکه › مصرف داده",
            ),
            (
                "Network profile",
                "نوع شبکه",
                "Network & internet › Wi-Fi or Ethernet › Properties › Network profile type",
                "شبکه و اینترنت › وای‌فای یا اترنت › ویژگی‌ها › نوع شبکه",
            ),
            (
                "Sharing options",
                "گزینه‌های اشتراک‌گذاری",
                "Network & internet › Advanced network settings › Advanced sharing settings",
                "شبکه و اینترنت › تنظیمات پیشرفته شبکه › اشتراک‌گذاری پیشرفته",
            ),
            (
                "Internet options",
                "گزینه‌های اینترنت",
                "Control Panel › Network and Internet › Internet Options",
                "کنترل پنل › شبکه و اینترنت › گزینه‌های اینترنت",
            ),
        ] {
            let path = t(path, path_fa);
            let mut sub = path.clone();
            let mut buttons = vec![json!({"label":t("Copy path","کپی مسیر"),"copy":path})];
            if en.starts_with("DNS") {
                sub += "\n";
                sub += &t(
                    "This needs administrator rights, which RustDeck never asks for.",
                    "این کار دسترسی مدیر می‌خواهد که RustDeck هرگز درخواست نمی‌کند.",
                );
                buttons.push(btn("net:details", t("Show DNS", "نمایش DNS")));
            }
            paths.push(row(en, t(en, fa), sub, buttons))
        }
        cards.push(group(
            t("Manual paths in Windows", "مسیرهای دستی در ویندوز"),
            paths,
        ));
        cards
    }
}
