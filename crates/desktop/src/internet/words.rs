//! Fixed words for the documented values of a snapshot. A value outside these lists becomes
//! "other", so a report built from words can never carry a name or an address.
use super::facts::{Text, unknown};
use serde_json::Value;

pub(super) type Words = &'static [(&'static str, &'static str, &'static str)];

pub(super) const KINDS: Words = &[
    ("Ethernet", "Ethernet", "اترنت"),
    ("Wi-Fi", "Wi-Fi", "وای‌فای"),
    ("Cellular", "Cellular", "شبکهٔ همراه"),
    ("PPP", "PPP", "PPP"),
    ("Tunnel", "Tunnel", "تونل"),
];
pub(super) const CLASSES: Words = &[
    ("physical", "hardware", "سخت‌افزاری"),
    ("virtual", "virtual", "مجازی"),
    ("ppp", "VPN or dial-up", "VPN یا شماره‌گیری"),
    ("tunnel", "tunnel", "تونل"),
];
pub(super) const ORIGINS: Words = &[
    ("dhcp", "automatic (DHCP)", "خودکار با DHCP"),
    ("router", "from the router", "از روتر"),
    ("temporary", "temporary, from the router", "موقت، از روتر"),
    ("manual", "set by hand", "دستی"),
    ("link_local", "this link only", "فقط همین لینک"),
    ("well_known", "well-known", "شناخته‌شده"),
];
pub(super) const ADDRESS_STATES: Words = &[
    ("preferred", "in use", "در حال استفاده"),
    ("deprecated", "being retired", "در حال کنار گذاشتن"),
    ("tentative", "being checked", "در حال بررسی"),
    ("duplicate", "duplicate", "تکراری"),
    ("invalid", "not valid", "نامعتبر"),
];
pub(super) const LEVELS: Words = &[
    ("internet", "internet access", "دسترسی به اینترنت"),
    ("constrained", "limited access", "دسترسی محدود"),
    ("local", "local network only", "فقط شبکهٔ محلی"),
    ("none", "no connection", "بدون اتصال"),
];
pub(super) const COSTS: Words = &[
    ("unrestricted", "unrestricted", "نامحدود"),
    ("fixed", "fixed allowance", "حجم مشخص"),
    ("variable", "usage based", "بر اساس مصرف"),
];

/// The word for a value. Missing and "unknown" both mean that Windows did not report it.
pub(super) fn word(value: &Value, words: Words, t: Text) -> String {
    match value.as_str() {
        None | Some("unknown") => unknown(t),
        Some(text) => words
            .iter()
            .find(|(key, _, _)| *key == text)
            .map_or_else(|| t("other", "نوع دیگر"), |(_, en, fa)| t(en, fa)),
    }
}

pub(super) fn yes_no(value: &Value, t: Text) -> String {
    match value.as_bool() {
        Some(true) => t("Yes", "بله"),
        Some(false) => t("No", "خیر"),
        None => unknown(t),
    }
}

/// Rounded down to the largest useful unit. Windows counts these in seconds.
pub(super) fn duration(value: &Value, t: Text) -> String {
    let Some(seconds) = value.as_u64() else {
        return if value == "forever" {
            t("no end", "بدون پایان")
        } else {
            unknown(t)
        };
    };
    match seconds {
        0 => t("expired", "منقضی"),
        1..120 => t(&format!("{seconds} s"), &format!("{seconds} ثانیه")),
        120..7200 => t(
            &format!("{} min", seconds / 60),
            &format!("{} دقیقه", seconds / 60),
        ),
        7200..172_800 => t(
            &format!("{} h", seconds / 3600),
            &format!("{} ساعت", seconds / 3600),
        ),
        _ => t(
            &format!("{} days", seconds / 86_400),
            &format!("{} روز", seconds / 86_400),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn only_listed_words_pass() {
        let t: Text = &|a, _| a.to_owned();
        assert_eq!(word(&json!("dhcp"), ORIGINS, t), "automatic (DHCP)");
        assert_eq!(word(&json!("Office 192.0.2.1"), ORIGINS, t), "other");
        assert_eq!(word(&Value::Null, KINDS, t), unknown(t));
        assert_eq!(word(&json!("unknown"), LEVELS, t), unknown(t));
        assert_eq!(yes_no(&Value::Null, t), unknown(t));
    }
    #[test]
    fn lifetimes_read_like_a_clock() {
        let t: Text = &|a, _| a.to_owned();
        for (value, text) in [
            (json!(0), "expired"),
            (json!(119), "119 s"),
            (json!(3600), "60 min"),
            (json!(86_400), "24 h"),
            (json!(691_200), "8 days"),
            (json!("forever"), "no end"),
        ] {
            assert_eq!(duration(&value, t), text);
        }
    }
}
