//! Numeric address math only. Never resolve a name, probe a host or enumerate a range.
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Debug)]
struct Subnet {
    network: String,
    mask: String,
    first: String,
    last: String,
    count: String,
    broadcast: Option<String>,
    point_to_point: bool,
    v4: bool,
}

fn calculate(input: &str) -> Option<Subnet> {
    let normalized = domain::normalize(input);
    let (address, prefix) = normalized.split_once('/')?;
    let prefix = prefix.trim();
    if prefix.len() > 3 || !prefix.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let width = prefix.parse::<u32>().ok()?;
    match address.trim().parse::<IpAddr>().ok()? {
        IpAddr::V4(ip) => {
            let bits = 32u32.checked_sub(width)?;
            let count = 1_u64 << bits;
            let mask = !((count - 1) as u32);
            let network = u32::from(ip) & mask;
            let last = network | !mask;
            // Both addresses on a /31 can serve as point-to-point endpoints. A /32 names a host.
            let reserved = u32::from(width < 31);
            Some(Subnet {
                network: format!("{}/{width}", Ipv4Addr::from(network)),
                mask: Ipv4Addr::from(mask).to_string(),
                first: Ipv4Addr::from(network + reserved).to_string(),
                last: Ipv4Addr::from(last - reserved).to_string(),
                count: (count - u64::from(reserved) * 2).to_string(),
                broadcast: (width < 31).then(|| Ipv4Addr::from(last).to_string()),
                point_to_point: width == 31,
                v4: true,
            })
        }
        IpAddr::V6(ip) => {
            let bits = 128u32.checked_sub(width)?;
            let mask = u128::MAX.checked_shl(bits).unwrap_or(0);
            let network = u128::from(ip) & mask;
            // 2^128 cannot fit in a u128. Keep the full exact count even for /0.
            let count = 1u128
                .checked_shl(bits)
                .map(|n| n.to_string())
                .unwrap_or_else(|| "340282366920938463463374607431768211456".into());
            Some(Subnet {
                network: format!("{}/{width}", Ipv6Addr::from(network)),
                mask: Ipv6Addr::from(mask).to_string(),
                first: Ipv6Addr::from(network).to_string(),
                last: Ipv6Addr::from(network | !mask).to_string(),
                count,
                broadcast: None,
                point_to_point: false,
                v4: false,
            })
        }
    }
}

/// What the page shows. Everything here is typed by the user and kept in memory only.
#[derive(Default)]
pub(super) struct Tools {
    input: Option<String>,
}
impl Tools {
    pub fn calculate(&mut self, text: &str) {
        self.input = Some(text.chars().take(96).collect());
    }
    /// Offline address tools beyond the calculator. None is registered yet.
    pub fn action(&mut self, _name: &str, _value: &str) -> Result<(), String> {
        Err("2: Unknown address tool.".into())
    }
    pub fn panel(&self, t: &impl Fn(&str, &str) -> String) -> Value {
        panel(self.input.as_deref(), t)
    }
}

fn panel(input: Option<&str>, t: &impl Fn(&str, &str) -> String) -> Value {
    let mut panel = json!({"special":"subnet","input":input.unwrap_or_default()});
    let Some(input) = input else { return panel };
    let Some(net) = calculate(input) else {
        panel["error"] = json!(t(
            "Enter an IP address with a prefix. Use 0–32 for IPv4 or 0–128 for IPv6.",
            "نشانی IP را با پیشوند وارد کنید. برای IPv4 از ۰ تا ۳۲ و برای IPv6 از ۰ تا ۱۲۸ استفاده کنید."
        ));
        return panel;
    };
    let mut fields = Vec::new();
    let mut add = |en, fa, value: &str| fields.push(json!({"label":t(en,fa),"value":value}));
    add("Network", "نشانی شبکه", &net.network);
    add("Mask", "ماسک", &net.mask);
    if net.v4 {
        add("First host", "اولین میزبان", &net.first);
        add("Last host", "آخرین میزبان", &net.last);
        add("Host addresses", "تعداد نشانی‌های میزبان", &net.count);
    } else {
        add("First address", "اولین نشانی", &net.first);
        add("Last address", "آخرین نشانی", &net.last);
        add("Total addresses", "تعداد کل نشانی‌ها", &net.count);
    }
    if let Some(broadcast) = net.broadcast {
        add("Broadcast", "نشانی پخشی", &broadcast);
    }
    panel["fields"] = json!(fields);
    panel["note"] = json!(if net.point_to_point {
        t(
            "A /31 assumes a point-to-point link with two endpoints.",
            "پیشوند ‎/31 برای پیوند نقطه‌به‌نقطه با دو سر در نظر گرفته می‌شود.",
        )
    } else if !net.v4 {
        t(
            "IPv6 has no broadcast. This count includes every address in the prefix.",
            "در IPv6 نشانی پخشی وجود ندارد. شمارش شامل تمام نشانی‌های پیشوند است.",
        )
    } else {
        t(
            "Host counts reflect the prefix only. Local reservations may reduce availability.",
            "تعداد میزبان فقط از پیشوند محاسبه می‌شود. نشانی‌های رزروشده ممکن است تعداد قابل استفاده را کاهش دهند.",
        )
    });
    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ipv4_excludes_reserved_ends_except_for_point_to_point_and_single_hosts() {
        let net = calculate("۱۹۲.۰.۲.۴۲/۲۷").unwrap();
        assert_eq!(net.network, "192.0.2.32/27");
        assert_eq!(net.mask, "255.255.255.224");
        assert_eq!(net.first, "192.0.2.33");
        assert_eq!(net.last, "192.0.2.62");
        assert_eq!(net.broadcast.as_deref(), Some("192.0.2.63"));
        assert_eq!(net.count, "30");
        let pair = calculate("192.0.2.7/31").unwrap();
        assert_eq!(pair.first, "192.0.2.6");
        assert_eq!(pair.last, "192.0.2.7");
        assert!(pair.broadcast.is_none());
        assert_eq!(pair.count, "2");
        let host = calculate("255.255.255.255/32").unwrap();
        assert_eq!(host.first, host.last);
        assert_eq!(host.count, "1");
        assert_eq!(calculate("0.0.0.0/0").unwrap().count, "4294967294");
    }
    #[test]
    fn ipv6_handles_the_full_range_and_never_reserves_a_broadcast_address() {
        let net = calculate("2001:DB8::f/64").unwrap();
        assert_eq!(net.network, "2001:db8::/64");
        assert_eq!(net.last, "2001:db8::ffff:ffff:ffff:ffff");
        assert_eq!(net.count, "18446744073709551616");
        assert!(net.broadcast.is_none());
        assert_eq!(calculate("::1/128").unwrap().count, "1");
        let all = calculate("::1/0").unwrap();
        assert_eq!(all.mask, "::");
        assert_eq!(all.count, "340282366920938463463374607431768211456");
    }
    #[test]
    fn invalid_cidr_never_returns_a_previous_network() {
        for bad in [
            "",
            "localhost/8",
            "127.1/8",
            "192.0.2.1/33",
            "::/129",
            "::/-1",
            "::/+1",
            "::/64/5",
            "fe80::1%12/64",
            "2001:db8::",
        ] {
            assert!(calculate(bad).is_none(), "{bad}");
            let card = panel(Some(bad), &|en, _| en.to_owned());
            assert!(card["error"].is_string() && card["fields"].is_null());
        }
    }
}
