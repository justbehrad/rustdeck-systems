//! Counters of the selected adapter. The meter itself runs in view/NetTraffic.cs.
use super::format_number;
use crate::{pages::group, state::App};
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
            let r = format_number(&a[format!("rx_{field}")], unit);
            let s = format_number(&a[format!("tx_{field}")], unit);
            usage.push(self.net_value(
                field,
                t(en, fa),
                format!(
                    "{}  {r}     ·     {}  {s}",
                    t("Received", "دریافت"),
                    t("Sent", "ارسال")
                ),
            ))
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
