//! What an address is for, from fixed RFC ranges, and where its reverse DNS records live.
use super::math::{Net, ones, show, width};

/// Special IPv4 ranges: address, prefix, English, Persian, RFC. The longest match wins.
const V4: &[(&str, u32, &str, &str, u32)] = &[
    ("0.0.0.0", 32, "Unspecified", "نامشخص", 1122),
    ("255.255.255.255", 32, "Limited broadcast", "پخش محدود", 919),
    (
        "192.0.0.0",
        24,
        "IETF protocol assignments",
        "تخصیص‌های پروتکل IETF",
        6890,
    ),
    ("192.0.2.0", 24, "Documentation", "ویژهٔ مستندات", 5737),
    ("198.51.100.0", 24, "Documentation", "ویژهٔ مستندات", 5737),
    ("203.0.113.0", 24, "Documentation", "ویژهٔ مستندات", 5737),
    (
        "192.88.99.0",
        24,
        "Former 6to4 relay (deprecated)",
        "رلهٔ پیشین 6to4 (منسوخ)",
        7526,
    ),
    ("169.254.0.0", 16, "Link-local", "محلیِ پیوند", 3927),
    ("192.168.0.0", 16, "Private", "خصوصی", 1918),
    ("198.18.0.0", 15, "Benchmarking", "آزمون کارایی", 2544),
    ("172.16.0.0", 12, "Private", "خصوصی", 1918),
    (
        "100.64.0.0",
        10,
        "Shared address space (carrier NAT)",
        "فضای نشانی اشتراکی (NAT ارائه‌دهنده)",
        6598,
    ),
    ("0.0.0.0", 8, "This network", "همین شبکه", 791),
    ("10.0.0.0", 8, "Private", "خصوصی", 1918),
    ("127.0.0.0", 8, "Loopback", "حلقهٔ بازگشت", 1122),
    ("224.0.0.0", 4, "Multicast", "چندپخشی", 5771),
    ("240.0.0.0", 4, "Reserved", "رزروشده", 1112),
];

const V6: &[(&str, u32, &str, &str, u32)] = &[
    ("::", 128, "Unspecified", "نامشخص", 4291),
    ("::1", 128, "Loopback", "حلقهٔ بازگشت", 4291),
    ("::ffff:0:0", 96, "IPv4-mapped", "نگاشت‌شده از IPv4", 4291),
    (
        "64:ff9b::",
        96,
        "IPv4/IPv6 translation",
        "ترجمهٔ IPv4/IPv6",
        6052,
    ),
    ("100::", 64, "Discard only", "فقط دورریز", 6666),
    (
        "64:ff9b:1::",
        48,
        "Local IPv4/IPv6 translation",
        "ترجمهٔ محلی IPv4/IPv6",
        8215,
    ),
    ("2001:2::", 48, "Benchmarking", "آزمون کارایی", 5180),
    ("2001::", 32, "Teredo tunnelling", "تونل Teredo", 4380),
    ("2001:db8::", 32, "Documentation", "ویژهٔ مستندات", 3849),
    (
        "2001::",
        23,
        "IETF protocol assignments",
        "تخصیص‌های پروتکل IETF",
        2928,
    ),
    ("3fff::", 20, "Documentation", "ویژهٔ مستندات", 9637),
    ("2002::", 16, "6to4", "6to4", 3056),
    ("fe80::", 10, "Link-local", "محلیِ پیوند", 4291),
    ("ff00::", 8, "Multicast", "چندپخشی", 4291),
    ("fc00::", 7, "Unique local", "محلیِ یکتا", 4193),
    ("2000::", 3, "Global unicast", "تک‌پخشی سراسری", 4291),
];

/// English name, Persian name and the RFC of the range holding this address.
pub fn kind(v4: bool, address: u128) -> (&'static str, &'static str, Option<u32>) {
    for (base, prefix, en, fa, rfc) in if v4 { V4 } else { V6 } {
        let Ok((_, base)) = super::math::address(base) else {
            continue;
        };
        if address & !ones(width(v4) - prefix) == base {
            return (en, fa, Some(*rfc));
        }
    }
    if v4 {
        ("Public (no special range)", "عمومی (بدون بازهٔ ویژه)", None)
    } else {
        (
            "Reserved or unassigned",
            "رزروشده یا تخصیص‌نیافته",
            Some(4291),
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Zone {
    /// The prefix ends on a label boundary.
    One(String),
    /// An IPv4 prefix longer than /24 lives inside this /24 zone (RFC 2317).
    Within(String),
    /// A shorter prefix between boundaries covers several zones: first, last, how many.
    Many(String, String, u32),
}

fn name(v4: bool, address: u128, labels: u32) -> String {
    let (size, root) = if v4 {
        (8, "in-addr.arpa")
    } else {
        (4, "ip6.arpa")
    };
    let mut parts: Vec<String> = (0..labels)
        .map(|i| {
            let part = (address >> (width(v4) - size * (i + 1))) & ones(size);
            if v4 {
                part.to_string()
            } else {
                format!("{part:x}")
            }
        })
        .collect();
    parts.reverse();
    parts.push(root.into());
    parts.join(".")
}

pub fn zone(net: &Net) -> Zone {
    let size = if net.v4 { 8 } else { 4 };
    if net.prefix.is_multiple_of(size) {
        Zone::One(name(net.v4, net.start(), net.prefix / size))
    } else if net.v4 && net.prefix > 24 {
        Zone::Within(name(true, net.start(), 3))
    } else {
        let labels = net.prefix.div_ceil(size);
        Zone::Many(
            name(net.v4, net.start(), labels),
            name(net.v4, net.end(), labels),
            1 << (labels * size - net.prefix),
        )
    }
}

/// The address itself, for a note.
pub fn typed(net: &Net) -> String {
    show(net.v4, net.address)
}
