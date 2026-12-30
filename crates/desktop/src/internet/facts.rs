//! Plain questions about one adapter of the snapshot. No text, no Windows calls.
//! None always means that Windows did not report it, an empty list that there is nothing.
use serde_json::Value;
use std::net::IpAddr;

pub(super) type Text<'a> = &'a dyn Fn(&str, &str) -> String;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum State {
    Connected,
    TurnedOff,
    Disconnected,
    NotReady,
    Unknown,
}
impl State {
    pub fn of(a: &Value) -> Self {
        if a["admin"] == "down" {
            return Self::TurnedOff;
        }
        match a["up"].as_bool() {
            Some(true) => Self::Connected,
            Some(false) if a["media"] == "disconnected" => Self::Disconnected,
            Some(false) => Self::NotReady,
            None => Self::Unknown,
        }
    }
    pub fn text(self, t: Text) -> String {
        match self {
            Self::Connected => t("Connected", "وصل"),
            Self::TurnedOff => t("Turned off in Windows", "در ویندوز خاموش است"),
            Self::Disconnected => t("Disconnected", "قطع"),
            Self::NotReady => t("Not ready", "آماده نیست"),
            Self::Unknown => unknown(t),
        }
    }
}

pub(super) fn unknown(t: Text) -> String {
    t("Not reported by Windows", "ویندوز گزارش نکرده است")
}

fn ip(v: &Value) -> Option<IpAddr> {
    v.as_str()?.split('/').next()?.parse().ok()
}

fn is_link_local(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_link_local(),
        IpAddr::V6(v) => v.is_unicast_link_local(),
    }
}

/// Addresses of one family with their origin and state.
pub(super) fn addresses(a: &Value, family: u64) -> Option<Vec<&Value>> {
    let rows = a["addresses"].as_array()?;
    Some(rows.iter().filter(|r| r["family"] == family).collect())
}

/// Addresses that reach beyond this link and that Windows did not reject.
pub(super) fn routable(a: &Value, family: u64) -> Option<Vec<&Value>> {
    let mut rows = addresses(a, family)?;
    rows.retain(|r| {
        ip(&r["address"]).is_some_and(|ip| !is_link_local(&ip))
            && !matches!(r["state"].as_str(), Some("duplicate" | "invalid"))
    });
    Some(rows)
}

/// No longer used for new connections, or past its lifetime.
pub(super) fn is_aging(row: &Value) -> bool {
    row["state"] == "deprecated" || row["preferred"] == 0 || row["valid"] == 0
}

/// Addresses of private networks. They never lead to the internet by themselves.
pub(super) fn is_unique_local(row: &Value) -> bool {
    matches!(ip(&row["address"]), Some(IpAddr::V6(v)) if v.is_unique_local())
}

/// IPv4 addresses that Windows picked itself because no server answered.
pub(super) fn self_assigned(a: &Value) -> Vec<&Value> {
    let rows = addresses(a, 4).unwrap_or_default();
    let own = |r: &&Value| {
        r["origin"] != "manual" && ip(&r["address"]).is_some_and(|ip| is_link_local(&ip))
    };
    if rows.iter().all(own) {
        rows
    } else {
        Vec::new()
    }
}

/// Whether anything leaves through this adapter for a family. A next hop without an address is a
/// direct route, which point-to-point links use.
pub(super) fn has_default_route(a: &Value, family: u64) -> Option<bool> {
    let listed = a["gateway"].as_array()?;
    let v4 = family == 4;
    let gateway = listed.iter().filter_map(ip).any(|ip| ip.is_ipv4() == v4);
    let route = a["routes"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|r| r["family"] == family);
    Some(gateway || route)
}

fn contains(prefix: &str, ip: &IpAddr) -> bool {
    let Some((base, length)) = prefix.split_once('/') else {
        return false;
    };
    let (Ok(base), Ok(length)) = (base.parse::<IpAddr>(), length.parse::<u32>()) else {
        return false;
    };
    match (base, ip) {
        (IpAddr::V4(a), IpAddr::V4(b)) if (1..=32).contains(&length) => {
            (u32::from(a) ^ u32::from(*b)) >> (32 - length) == 0
        }
        (IpAddr::V6(a), IpAddr::V6(b)) if (1..=128).contains(&length) => {
            (u128::from(a) ^ u128::from(*b)) >> (128 - length) == 0
        }
        _ => false,
    }
}

/// Gateways that no directly connected network contains. Unknown without any network.
pub(super) fn distant_gateways(a: &Value) -> Vec<String> {
    let nets: Vec<&str> = ["prefixes", "ipv4", "ipv6"]
        .iter()
        .flat_map(|key| list(a, key))
        .collect();
    let gateways = a["gateway"].as_array().into_iter().flatten();
    gateways
        .filter_map(ip)
        .filter(|ip| {
            let family = nets.iter().filter(|n| n.contains(':') == ip.is_ipv6());
            !ip.is_unspecified()
                && !is_link_local(ip)
                && family.clone().count() > 0
                && !family.clone().any(|n| contains(n, ip))
        })
        .map(|ip| ip.to_string())
        .collect()
}

/// Windows lists fec0:0:0:ffff::1 to ::3 where no IPv6 server is known. They stand for nothing.
fn is_placeholder(ip: &IpAddr) -> bool {
    matches!(ip, IpAddr::V6(v) if v.segments()[..7] == [0xfec0, 0, 0, 0xffff, 0, 0, 0])
}

/// DNS servers without the placeholders of Windows.
pub(super) fn dns(a: &Value) -> Option<Vec<IpAddr>> {
    let servers = a["dns"].as_array()?.iter().filter_map(ip);
    Some(servers.filter(|ip| !is_placeholder(ip)).collect())
}

pub(super) fn is_private_link(ip: &IpAddr) -> bool {
    ip.is_ipv4() && is_link_local(ip)
}

/// Smallest packet size of the enabled IP versions.
pub(super) fn mtu(a: &Value) -> Option<u64> {
    let rows = ["mtu4", "mtu6"].iter().filter_map(|key| a[*key].as_u64());
    rows.min()
        .or_else(|| a["mtu"].as_u64())
        .filter(|n| (1..u64::from(u32::MAX)).contains(n))
}

/// Packet sizes for display. The IP layer can use another size than the adapter and differs per version.
pub(super) fn mtu_text(a: &Value) -> Option<String> {
    let own = |key: &str| {
        a[key]
            .as_u64()
            .filter(|n| (1..u64::from(u32::MAX)).contains(n))
    };
    match (own("mtu4"), own("mtu6")) {
        (Some(v4), Some(v6)) if v4 != v6 => Some(format!("IPv4 {v4} / IPv6 {v6}")),
        _ => mtu(a).map(|n| n.to_string()),
    }
}

/// Networks for display, without the single addresses that Windows lists next to them.
pub(super) fn networks(a: &Value) -> Vec<&str> {
    let mut rows = list(a, "prefixes");
    rows.retain(|p| !p.ends_with(if p.contains(':') { "/128" } else { "/32" }));
    rows
}

/// Percentage of packets with this fault. Needs traffic to mean anything.
pub(super) fn share(a: &Value, side: &str, fault: &str) -> Option<f64> {
    let bad = a[format!("{side}_{fault}")].as_u64()?;
    let good = a[format!("{side}_packets")].as_u64()?;
    let all = good.checked_add(bad).filter(|n| *n > 0)?;
    Some(bad as f64 * 100. / all as f64)
}

/// Active default routes that share the lowest metric of a family, when there are at least two.
pub(super) fn tied(all: &[Value], family: u64) -> Vec<(&Value, u64)> {
    let mut rows: Vec<_> = all
        .iter()
        .filter(|a| a["up"] == true)
        .filter_map(|a| {
            let routes = a["routes"].as_array()?.iter();
            let own = routes.filter(|r| r["family"] == family);
            Some((a, own.filter_map(|r| r["metric"].as_u64()).min()?))
        })
        .collect();
    let lowest = rows.iter().map(|(_, metric)| *metric).min();
    rows.retain(|(_, metric)| Some(*metric) == lowest);
    if rows.len() < 2 { Vec::new() } else { rows }
}

/// A VPN, dial-up, tunnel or virtual adapter. Unknown kinds do not count.
pub(super) fn is_layered(a: &Value) -> bool {
    matches!(a["class"].as_str(), Some("ppp" | "tunnel" | "virtual"))
}

pub(super) fn list<'a>(a: &'a Value, key: &str) -> Vec<&'a str> {
    let rows = a[key].as_array().into_iter().flatten();
    rows.filter_map(Value::as_str).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Why {
    Preferred,
    Gateway,
    Active,
    Idle,
}
/// The adapter the overview describes: the one Windows prefers, otherwise the most useful one.
pub(super) fn chosen<'a>(all: &'a [Value], profile: &Value) -> Option<(&'a Value, Why)> {
    let preferred = || {
        let id = profile["id"].as_str()?;
        all.iter().find(|a| a["id"] == id)
    };
    let up = |a: &&Value| a["up"] == true;
    let gateway = |a: &&Value| up(a) && !list(a, "gateway").is_empty();
    preferred()
        .map(|a| (a, Why::Preferred))
        .or_else(|| Some((all.iter().find(gateway)?, Why::Gateway)))
        .or_else(|| Some((all.iter().find(up)?, Why::Active)))
        .or_else(|| Some((all.first()?, Why::Idle)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn unknown_disconnected_and_turned_off_stay_apart() {
        for (row, state) in [
            (json!({"up":true,"admin":"up"}), State::Connected),
            (json!({"up":false,"admin":"down"}), State::TurnedOff),
            (
                json!({"up":false,"media":"disconnected"}),
                State::Disconnected,
            ),
            (json!({"up":false,"media":null}), State::NotReady),
            (json!({}), State::Unknown),
        ] {
            assert_eq!(State::of(&row), state);
        }
    }
    #[test]
    fn a_gateway_is_distant_only_when_no_network_contains_it() {
        let mut a = json!({"gateway":["192.0.2.1","fe80::1","0.0.0.0"],"ipv4":["192.0.2.9/24"],
            "ipv6":["2001:db8::9/64"],"prefixes":[]});
        assert!(distant_gateways(&a).is_empty());
        a["ipv4"] = json!(["198.51.100.9/24"]);
        assert_eq!(distant_gateways(&a), ["192.0.2.1"]);
        // Hosting networks use a /32 address with a direct route to the gateway.
        a["ipv4"] = json!(["198.51.100.9/32"]);
        a["prefixes"] = json!(["192.0.2.1/32"]);
        assert!(distant_gateways(&a).is_empty());
        // Without any network of that family there is nothing to compare with.
        a["ipv4"] = json!([]);
        a["prefixes"] = json!([]);
        assert!(distant_gateways(&a).is_empty());
        assert!(!contains("192.0.2.0/0", &"192.0.2.1".parse().unwrap()));
    }
    #[test]
    fn only_equal_lowest_metrics_of_active_adapters_tie() {
        let route = |up: bool, metric: u32| json!({"up":up,"routes":[{"family":4,"metric":metric},{"family":4,"metric":9000}]});
        assert_eq!(
            tied(&[route(true, 25), route(true, 25), route(true, 50)], 4).len(),
            2
        );
        assert!(tied(&[route(true, 25), route(false, 25)], 4).is_empty());
        assert!(tied(&[route(true, 25), route(true, 30)], 4).is_empty());
        assert!(tied(&[route(true, 25), route(true, 25)], 6).is_empty());
        assert!(tied(&[json!({"up":true,"routes":null})], 4).is_empty());
    }
    #[test]
    fn the_overview_follows_windows_and_falls_back_in_order() {
        let idle = json!({"id":"a","up":false,"gateway":[]});
        let local = json!({"id":"b","up":true,"gateway":[]});
        let routed = json!({"id":"c","up":true,"gateway":["192.0.2.1"]});
        let all = [idle, local, routed];
        let pick = |all: &[Value], id: &str| {
            chosen(all, &json!({"id":id})).map(|(a, why)| (a["id"].clone(), why))
        };
        assert_eq!(pick(&all, "a"), Some((json!("a"), Why::Preferred)));
        assert_eq!(pick(&all, "gone"), Some((json!("c"), Why::Gateway)));
        assert_eq!(pick(&all[..2], ""), Some((json!("b"), Why::Active)));
        assert_eq!(pick(&all[..1], ""), Some((json!("a"), Why::Idle)));
        assert_eq!(pick(&[], ""), None);
    }
    #[test]
    fn placeholders_are_no_servers_and_shares_need_traffic() {
        let a = json!({"dns":["fec0:0:0:ffff::1","fec0:0:0:ffff::2","fec0:0:0:ffff::3"]});
        assert_eq!(dns(&a), Some(vec![]));
        assert_eq!(dns(&json!({})), None);
        let a = json!({"rx_packets":990,"rx_errors":10,"tx_packets":0,"tx_errors":0});
        assert_eq!(share(&a, "rx", "errors"), Some(1.));
        assert_eq!(share(&a, "tx", "errors"), None);
        assert_eq!(share(&a, "rx", "drops"), None);
        assert_eq!(
            mtu(&json!({"mtu":1500,"mtu4":1420,"mtu6":1280})),
            Some(1280)
        );
        assert_eq!(mtu(&json!({"mtu":u32::MAX})), None);
        assert_eq!(
            mtu_text(&json!({"mtu4":1000,"mtu6":1500})).unwrap(),
            "IPv4 1000 / IPv6 1500"
        );
        assert_eq!(
            mtu_text(&json!({"mtu":1500,"mtu4":1500,"mtu6":null})).unwrap(),
            "1500"
        );
        let a =
            json!({"prefixes":["192.0.2.0/24","192.0.2.9/32","2001:db8::/64","2001:db8::9/128"]});
        assert_eq!(networks(&a), ["192.0.2.0/24", "2001:db8::/64"]);
    }
}
