use super::math::*;
use super::{Tools, facts};
use serde_json::Value;

fn en(en: &str, _: &str) -> String {
    en.to_owned()
}
fn run(name: &str, value: &str) -> Value {
    let mut tools = Tools::default();
    tools.action(name, value).unwrap();
    tools.panel(&en)
}
fn field<'a>(card: &'a Value, label: &str) -> &'a str {
    card["fields"]
        .as_array()
        .and_then(|f| f.iter().find(|f| f["label"] == label))
        .and_then(|f| f["value"].as_str())
        .unwrap_or_else(|| panic!("no {label} in {card}"))
}

#[test]
fn ipv4_excludes_reserved_ends_except_for_point_to_point_and_single_hosts() {
    let net = run("calculate", "۱۹۲.۰.۲.۴۲/۲۷");
    assert_eq!(field(&net, "Network"), "192.0.2.32/27");
    assert_eq!(field(&net, "Mask"), "255.255.255.224");
    assert_eq!(field(&net, "Wildcard mask"), "0.0.0.31");
    assert_eq!(field(&net, "First host"), "192.0.2.33");
    assert_eq!(field(&net, "Last host"), "192.0.2.62");
    assert_eq!(field(&net, "Broadcast"), "192.0.2.63");
    assert_eq!(field(&net, "Host addresses"), "30");
    let pair = run("calculate", "192.0.2.7/31");
    assert_eq!(field(&pair, "First host"), "192.0.2.6");
    assert_eq!(field(&pair, "Host addresses"), "2");
    assert!(!pair.to_string().contains("Broadcast"));
    let host = run("calculate", "192.0.2.255/32");
    assert_eq!(field(&host, "Host addresses"), "1");
    assert_eq!(
        field(&run("calculate", "192.0.2.1/0"), "Host addresses"),
        "4294967294"
    );
}

#[test]
fn ipv6_handles_the_full_range() {
    let net = run("calculate", "2001:DB8::f/64");
    assert_eq!(field(&net, "Network"), "2001:db8::/64");
    assert_eq!(field(&net, "Total addresses"), "18446744073709551616");
    let all = run("calculate", "2001:db8::1/0");
    assert_eq!(
        field(&all, "Total addresses"),
        "340282366920938463463374607431768211456"
    );
    assert_eq!(
        field(&run("calculate", "2001:db8::1/128"), "Total addresses"),
        "1"
    );
}

#[test]
fn masks_are_accepted_and_each_mistake_has_its_own_message() {
    for text in [
        "192.0.2.42 255.255.255.224",
        "192.0.2.42/255.255.255.224",
        "١٩٢.٠.٢.٤٢ / 27",
        "\u{200e}192.0.2.42/27\u{200f}",
    ] {
        assert_eq!(
            network(text, false).unwrap().text(),
            "192.0.2.32/27",
            "{text}"
        );
    }
    for (bad, problem) in [
        ("", Problem::Empty),
        ("example.test/8", Problem::Name),
        ("192.1/8", Problem::Address),
        ("192.0.2.1/33", Problem::Prefix(32)),
        ("192.0.2.1/-1", Problem::Prefix(32)),
        ("2001:db8::/129", Problem::Prefix(128)),
        ("2001:db8::%1/64", Problem::Zone),
        ("2001:db8::", Problem::NeedPrefix),
        ("192.0.2.1 24", Problem::Form),
        ("192.0.2.1/255.0.255.0", Problem::Holes),
        ("192.0.2.1 0.0.0.31", Problem::Wildcard),
    ] {
        assert_eq!(network(bad, false), Err(problem), "{bad}");
        let card = run("calculate", bad);
        assert!(
            card["error"].is_string() && card["fields"].is_null(),
            "{bad}"
        );
    }
    let long = format!("192.0.2.1/24{}x", " ".repeat(FIELD));
    assert!(run("calculate", &long)["fields"].is_null());
}

#[test]
fn contains_reports_the_four_relations() {
    let net = |s| network(s, true).unwrap();
    let a = net("192.0.2.0/24");
    assert_eq!(relation(&a, &net("192.0.2.9/24")), Ok(Relation::Equal));
    assert_eq!(relation(&a, &net("192.0.2.9")), Ok(Relation::Contains));
    assert_eq!(relation(&net("192.0.2.9"), &a), Ok(Relation::Inside));
    assert_eq!(
        relation(&a, &net("198.51.100.0/24")),
        Ok(Relation::Separate)
    );
    assert_eq!(relation(&a, &net("2001:db8::/32")), Err(Problem::Family));
    let card = run("contains", r#"{"a":"192.0.2.0/24","b":"192.0.2.128/25"}"#);
    assert_eq!(field(&card, "Shared addresses"), "128");
}

#[test]
fn split_counts_exactly_and_lists_at_most_64() {
    let card = run("split", r#"{"network":"192.0.2.0/24","prefix":"/26"}"#);
    assert_eq!(field(&card, "Number of subnets"), "4");
    assert_eq!(card["list"][3], "192.0.2.192/26");
    let all = run("split", r#"{"network":"2001:db8::/0","prefix":"128"}"#);
    assert_eq!(
        field(&all, "Number of subnets"),
        "340282366920938463463374607431768211456"
    );
    assert_eq!(all["list"].as_array().unwrap().len(), 64);
    assert_eq!(all["list"][63], "::3f/128");
    let same = run("split", r#"{"network":"2001:db8::/0","prefix":"0"}"#);
    assert_eq!(same["list"], serde_json::json!(["::/0"]));
    let short = run("split", r#"{"network":"192.0.2.0/24","prefix":"23"}"#);
    assert!(short["error"].as_str().unwrap().contains("/24"));
}

#[test]
fn ranges_and_summaries_are_exact_and_bounded() {
    assert_eq!(
        range("192.0.2.1", "192.0.2.6").unwrap(),
        [
            "192.0.2.1/32",
            "192.0.2.2/31",
            "192.0.2.4/31",
            "192.0.2.6/32"
        ]
    );
    assert_eq!(range("0.0.0.0", "255.255.255.255").unwrap(), ["0.0.0.0/0"]);
    assert_eq!(range("0.0.0.1", "255.255.255.254").unwrap().len(), 62);
    let top = "ffff:ffff:ffff:ffff:ffff:ffff:ffff:fffe";
    assert_eq!(range("::1", top).unwrap().len(), 254);
    assert_eq!(
        range("::", "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff").unwrap(),
        ["::/0"]
    );
    assert_eq!(range("192.0.2.2", "192.0.2.1"), Err(Problem::Order));
    assert_eq!(range("192.0.2.0/24", "192.0.2.1"), Err(Problem::NoPrefix));
    let (list, lines) =
        summarize("2001:db8::/33\n192.0.2.128/25\n\n۱۹۲.۰.۲.۰/۲۵\n192.0.2.7\r\n2001:db8:8000::/33")
            .unwrap();
    assert_eq!(list, ["192.0.2.0/24", "2001:db8::/32"]);
    assert_eq!(lines, 5);
    assert_eq!(summarize("192.0.2.1\nnope"), Err((2, Problem::Name)));
    assert_eq!(
        summarize(&"192.0.2.1\n".repeat(65)),
        Err((0, Problem::TooMany))
    );
}

#[test]
fn prefixes_and_masks_convert_both_ways() {
    for text in ["27", "/27", "255.255.255.224", "0.0.0.31"] {
        assert_eq!(convert(text).unwrap().v4, Some(27), "{text}");
    }
    assert_eq!(convert("ffff:ffff:ffff:ffff::").unwrap().v6, Some(64));
    assert_eq!(convert("64").unwrap().v4, None);
    assert!(convert("0.0.0.0").unwrap().ambiguous);
    assert_eq!(convert("255.0.255.0"), Err(Problem::Holes));
    assert_eq!(convert("129"), Err(Problem::Prefix(128)));
}

#[test]
fn address_types_and_reverse_zones() {
    let kind = |s| {
        let (v4, a) = address(s).unwrap();
        let (name, _, rfc) = facts::kind(v4, a);
        (name, rfc)
    };
    assert_eq!(kind("192.0.2.1"), ("Documentation", Some(5737)));
    assert_eq!(kind("100.64.0.1").1, Some(6598));
    assert_eq!(kind("172.31.255.255"), ("Private", Some(1918)));
    assert_eq!(kind("2001:db8::1"), ("Documentation", Some(3849)));
    assert_eq!(kind("fd00::1").0, "Unique local");
    assert_eq!(kind("fe80::1").0, "Link-local");
    let zone = |s| facts::zone(&network(s, false).unwrap());
    let one = |s: &str| facts::Zone::One(s.into());
    assert_eq!(zone("192.0.2.9/24"), one("2.0.192.in-addr.arpa"));
    assert_eq!(zone("192.0.2.9/32"), one("9.2.0.192.in-addr.arpa"));
    assert_eq!(zone("192.0.2.9/0"), one("in-addr.arpa"));
    assert_eq!(zone("2001:db8::/32"), one("8.b.d.0.1.0.0.2.ip6.arpa"));
    assert_eq!(
        zone("192.0.2.9/27"),
        facts::Zone::Within("2.0.192.in-addr.arpa".into())
    );
    assert_eq!(
        zone("198.51.100.0/22"),
        facts::Zone::Many(
            "100.51.198.in-addr.arpa".into(),
            "103.51.198.in-addr.arpa".into(),
            4
        )
    );
}

#[test]
fn requests_are_parsed_strictly_and_leave_no_old_answer() {
    let mut tools = Tools::default();
    tools
        .action("range", r#"{"first":"192.0.2.0","last":"192.0.2.3"}"#)
        .unwrap();
    for bad in [
        "",
        "[]",
        r#"{"first":"192.0.2.0"}"#,
        r#"{"first":"192.0.2.0","last":3}"#,
        r#"{"first":"a","last":"b","more":"c"}"#,
    ] {
        assert!(tools.action("range", bad).unwrap_err().starts_with("2:"));
        assert!(tools.panel(&en)["fields"].is_null(), "{bad}");
    }
    assert!(tools.action("probe", "").is_err());
    assert!(tools.action("mode", "probe").is_err());
    tools.calculate("192.0.2.1/24");
    tools.action("mode", "mask").unwrap();
    assert!(tools.panel(&en)["fields"].is_null());
    tools.action("mode", "calculate").unwrap();
    assert_eq!(tools.panel(&en)["input"], "192.0.2.1/24");
}
