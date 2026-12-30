//! Counters of the selected adapter. The meter itself runs in view/NetTraffic.cs.
use super::{facts, format_number, health};
use crate::{
    pages::{group, row},
    state::App,
};
use serde_json::{Value, json};

impl App {
    pub(super) fn net_traffic(&self, a: &Value) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        let mut cards = Vec::new();
        cards.push(json!({"special":"chart","id":a["id"],"name":a["name"],"online":a["up"]}));
        let mut usage = vec![];
        for (field, en, fa, unit) in [
            ("bytes", "Transferred", "داده جابه‌جا شده", "bytes"),
            ("packets", "Packets", "بسته‌ها", ""),
            ("errors", "Errors", "خطاها", ""),
            ("drops", "Discards", "بسته‌های کنار گذاشته‌شده", ""),
        ] {
            // A fault count says little without the packets it belongs to.
            let part = |side: &str| match (field, facts::share(a, side, field)) {
                ("errors" | "drops", Some(share)) => {
                    format!(" ({})", health::percent(share, &t))
                }
                _ => String::new(),
            };
            let r = format_number(&a[format!("rx_{field}")], unit) + &part("rx");
            let s = format_number(&a[format!("tx_{field}")], unit) + &part("tx");
            // Numbers keep their own reading direction inside a Persian line.
            let text = format!(
                "{} \u{2066}{r}\u{2069}  ·  {} \u{2066}{s}\u{2069}",
                t("Received", "دریافت"),
                t("Sent", "ارسال")
            );
            let plain = text.replace(['\u{2066}', '\u{2069}'], "");
            let copy = json!({"label":t("Copy","کپی"),"icon":"\u{e8c8}","copy":plain});
            usage.push(row(field, t(en, fa), text, vec![copy]));
        }
        cards.push(group(
            t(
                "Adapter totals since counters last reset",
                "مجموع از آخرین بازنشانی شمارنده‌ها",
            ),
            usage,
        ));
        cards
    }
}
