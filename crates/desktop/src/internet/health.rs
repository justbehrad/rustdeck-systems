//! Findings about the selected adapter from local observations. No network requests.
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::Value;

impl App {
    pub(super) fn net_health(&self, a: &Value) -> Vec<Value> {
        let t = |a: &str, b: &str| self.t(a, b);
        vec![
            group(
                t(
                    "Local checks · no network requests",
                    "بررسی محلی · بدون درخواست شبکه",
                ),
                local_checks(a, &t),
            ),
            group(
                "",
                vec![row(
                    "health-online",
                    t("Check external reachability", "بررسی دسترسی به اینترنت"),
                    t(
                        "Optional tests use the Windows network route, which may use another adapter.",
                        "آزمون‌های اختیاری از مسیر شبکهٔ ویندوز استفاده می‌کنند که ممکن است از آداپتور دیگری بگذرد.",
                    ),
                    vec![btn("net:3", t("View tests", "نمایش آزمون‌ها"))],
                )],
            ),
        ]
    }
}

/// Interpret the selected adapter only. Missing observations do not imply failures.
/// A split tunnel or local-only interface can legitimately have no default gateway.
fn local_checks(adapter: &Value, t: &impl Fn(&str, &str) -> String) -> Vec<Value> {
    let mut checks = vec![];
    let mut add = |id: &str, name: String, result: String, destination: &str, label: String| {
        checks.push(row(id, name, result, vec![btn(destination, label)]));
    };
    add(
        "health-link",
        t("Link", "اتصال"),
        if adapter["up"] == true {
            t(
                "Adapter is up. This alone does not confirm internet access.",
                "آداپتور متصل است. این مورد به تنهایی دسترسی به اینترنت را تأیید نمی‌کند.",
            )
        } else {
            t(
                "Adapter is down. Check its cable or wireless connection, then refresh.",
                "آداپتور قطع است. کابل یا اتصال بی‌سیم را بررسی کنید و دوباره وضعیت را بخوانید.",
            )
        },
        "net:reload",
        t("Check again", "بررسی دوباره"),
    );
    if adapter["up"] != true {
        return checks;
    }
    let addresses: Vec<_> = ["ipv4", "ipv6"]
        .iter()
        .filter_map(|key| adapter[*key].as_array())
        .flatten()
        .filter_map(|v| {
            v.as_str()?
                .split('/')
                .next()?
                .parse::<std::net::IpAddr>()
                .ok()
        })
        .collect();
    let local_only = addresses.iter().all(|ip| match ip {
        std::net::IpAddr::V4(v) => v.is_link_local(),
        std::net::IpAddr::V6(v) => v.is_unicast_link_local(),
    });
    add(
        "health-ip",
        t("IP assignment", "تخصیص IP"),
        if addresses.is_empty() {
            t(
                "No IP address reported. Check automatic or manual addressing.",
                "نشانی IP گزارش نشده است. تنظیم خودکار یا دستی را بررسی کنید.",
            )
        } else if local_only {
            t(
                "Only link-local addresses appear. Check DHCP if internet access is expected.",
                "فقط نشانی‌های محلی لینک دیده می‌شود. اگر انتظار دسترسی به اینترنت دارید، DHCP را بررسی کنید.",
            )
        } else {
            t(
                "At least one address is available beyond the local link.",
                "دست‌کم یک نشانی فراتر از لینک محلی ثبت شده است.",
            )
        },
        "net:1",
        t("Addresses", "نشانی‌ها"),
    );
    for (id, key, label, yes, no) in [
        (
            "health-route",
            "gateway",
            t("Default gateway", "دروازهٔ پیش‌فرض"),
            t("A default gateway is listed.", "دروازهٔ پیش‌فرض ثبت شده است."),
            t(
                "No default gateway listed. This can be normal for VPNs and local networks.",
                "دروازهٔ پیش‌فرضی ثبت نشده است. در VPN و شبکهٔ محلی این حالت می‌تواند طبیعی باشد.",
            ),
        ),
        (
            "health-dns",
            "dns",
            t("DNS configuration", "پیکربندی DNS"),
            t(
                "DNS servers are listed. Test resolution separately.",
                "سرویس‌های DNS ثبت شده‌اند. پاسخ‌گویی را جداگانه آزمایش کنید.",
            ),
            t(
                "No DNS server listed for this adapter. Windows can use another interface.",
                "برای این آداپتور DNS ثبت نشده است. ویندوز می‌تواند از رابط دیگری استفاده کند.",
            ),
        ),
    ] {
        add(
            id,
            label,
            if adapter[key].as_array().is_some_and(|v| !v.is_empty()) {
                yes
            } else {
                no
            },
            "net:1",
            t("Details", "جزئیات"),
        );
    }
    let errors = adapter["rx_errors"]
        .as_u64()
        .zip(adapter["tx_errors"].as_u64());
    add(
        "health-errors",
        t("Adapter errors", "خطاهای آداپتور"),
        match errors {
            Some((0, 0)) => t(
                "No receive or transmit errors in the current counters.",
                "شمارنده‌های فعلی هیچ خطای ارسال یا دریافتی ندارند.",
            ),
            Some(_) => t(
                "Errors recorded since the counter reset. Compare totals over time before diagnosing a fault.",
                "از زمان بازنشانی شمارنده‌ها خطا ثبت شده است. پیش از نتیجه‌گیری، تغییر تعداد خطاها را بررسی کنید.",
            ),
            None => t(
                "Error counters unavailable.",
                "شمارنده‌های خطا در دسترس نیستند.",
            ),
        },
        "net:2",
        t("Traffic", "ترافیک"),
    );
    checks
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn offline_findings_distinguish_local_only_and_dual_stack() {
        let t = |a: &str, _: &str| a.to_string();
        let mut a = json!({"up":false,"ipv4":["169.254.2.1/16"],"ipv6":["fe80::a/64"]});
        assert_eq!(local_checks(&a, &t).len(), 1);
        a["up"] = json!(true);
        let rows = local_checks(&a, &t);
        assert!(rows[1]["sub"].as_str().unwrap().contains("link-local"));
        assert!(rows[4]["sub"].as_str().unwrap().contains("unavailable"));
        a["ipv6"] = json!(["2001:db8::1/64"]);
        a["rx_errors"] = json!(1);
        a["tx_errors"] = json!(0);
        let rows = local_checks(&a, &t);
        assert!(rows[1]["sub"].as_str().unwrap().contains("beyond"));
        assert!(rows[4]["sub"].as_str().unwrap().contains("Errors recorded"));
    }
}
