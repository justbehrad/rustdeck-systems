//! Prefix arithmetic on 128-bit numbers. IPv4 uses the low 32 bits. Nothing here enumerates addresses.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The most characters one address, mask or prefix field may hold.
pub const FIELD: usize = 96;
/// The most lines that can be summarized at once, and the most subnets listed after a split.
pub const LINES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Empty,
    Long,
    Address,
    Name,
    Zone,
    NeedPrefix,
    NoPrefix,
    Prefix(u32),
    Holes,
    Wildcard,
    Family,
    Order,
    Shorter(u32),
    TooMany,
    Form,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Net {
    pub v4: bool,
    /// The address as typed, host bits included.
    pub address: u128,
    pub prefix: u32,
}

impl Net {
    pub fn width(&self) -> u32 {
        width(self.v4)
    }
    pub fn start(&self) -> u128 {
        self.address & !ones(self.width() - self.prefix)
    }
    pub fn end(&self) -> u128 {
        self.address | ones(self.width() - self.prefix)
    }
    pub fn text(&self) -> String {
        cidr(self.v4, self.start(), self.prefix)
    }
}

pub fn width(v4: bool) -> u32 {
    if v4 { 32 } else { 128 }
}

/// The lowest `bits` bits set.
pub fn ones(bits: u32) -> u128 {
    if bits == 0 {
        0
    } else {
        u128::MAX >> (128 - bits.min(128))
    }
}

/// Two to the power of `bits` (0 to 128) as an exact decimal number.
pub fn power(bits: u32) -> String {
    1u128
        .checked_shl(bits)
        .map(|n| n.to_string())
        // 2^128 is the one count that does not fit.
        .unwrap_or_else(|| "340282366920938463463374607431768211456".into())
}

pub fn show(v4: bool, value: u128) -> String {
    if v4 {
        Ipv4Addr::from(value as u32).to_string()
    } else {
        Ipv6Addr::from(value).to_string()
    }
}

pub fn cidr(v4: bool, value: u128, prefix: u32) -> String {
    format!("{}/{prefix}", show(v4, value))
}

pub fn mask(v4: bool, prefix: u32) -> u128 {
    ones(width(v4)) & !ones(width(v4) - prefix)
}

/// Digits of any script become ASCII and invisible direction marks from pasted text are dropped.
pub fn clean(text: &str) -> String {
    let visible: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .collect();
    domain::normalize(&visible)
}

fn field(text: &str) -> Result<String, Problem> {
    if text.chars().count() > FIELD {
        return Err(Problem::Long);
    }
    let text = clean(text);
    if text.is_empty() {
        return Err(Problem::Empty);
    }
    Ok(text)
}

fn number(ip: IpAddr) -> (bool, u128) {
    match ip {
        IpAddr::V4(ip) => (true, u32::from(ip).into()),
        IpAddr::V6(ip) => (false, ip.into()),
    }
}

fn bare(text: &str) -> Result<(bool, u128), Problem> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Problem::Empty);
    }
    if text.contains('%') {
        return Err(Problem::Zone);
    }
    if let Ok(ip) = text.parse::<IpAddr>() {
        return Ok(number(ip));
    }
    Err(
        if !text.contains(':') && text.chars().any(char::is_alphabetic) {
            Problem::Name
        } else {
            Problem::Address
        },
    )
}

/// The prefix length of a contiguous mask.
fn mask_length(v4: bool, value: u128) -> Result<u32, Problem> {
    let all = ones(width(v4));
    let length = (0..=width(v4)).find(|p| mask(v4, *p) == value);
    length.ok_or(if (value & value.wrapping_add(1)) == 0 && value < all {
        Problem::Wildcard
    } else {
        Problem::Holes
    })
}

/// A decimal prefix length, with or without the slash, or a mask of the same family.
fn length(v4: bool, text: &str) -> Result<u32, Problem> {
    let text = text.trim();
    let text = text.strip_prefix('/').unwrap_or(text).trim();
    if text.is_empty() {
        return Err(Problem::NeedPrefix);
    }
    if text.bytes().all(|c| c.is_ascii_digit()) {
        return text
            .parse::<u32>()
            .ok()
            .filter(|p| text.len() <= 3 && *p <= width(v4))
            .ok_or(Problem::Prefix(width(v4)));
    }
    match bare(text) {
        Ok((family, value)) if family == v4 => mask_length(v4, value),
        _ => Err(Problem::Prefix(width(v4))),
    }
}

/// `address/prefix`, `address/mask` or `address mask`. Without a prefix only when `host` allows it.
pub fn network(text: &str, host: bool) -> Result<Net, Problem> {
    let text = field(text)?;
    let (address, suffix) = match text.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => match text.split_once(' ') {
            // Only a mask may follow a space. A lone number there is too easy to mistype.
            Some((a, m)) if m.contains(['.', ':']) => (a, Some(m)),
            Some(_) => return Err(Problem::Form),
            None => (text.as_str(), None),
        },
    };
    let (v4, address) = bare(address)?;
    let prefix = match suffix {
        Some(s) => length(v4, s)?,
        None if host => width(v4),
        None => return Err(Problem::NeedPrefix),
    };
    Ok(Net {
        v4,
        address,
        prefix,
    })
}

/// One address with no prefix, for the ends of a range.
pub fn address(text: &str) -> Result<(bool, u128), Problem> {
    let text = field(text)?;
    if text.contains('/') {
        return Err(Problem::NoPrefix);
    }
    bare(&text)
}

/// The new prefix of a split: not shorter than the network's own.
pub fn longer(net: &Net, text: &str) -> Result<u32, Problem> {
    let prefix = length(net.v4, &field(text)?)?;
    if prefix < net.prefix {
        return Err(Problem::Shorter(net.prefix));
    }
    Ok(prefix)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    Equal,
    Contains,
    Inside,
    Separate,
}

pub fn relation(a: &Net, b: &Net) -> Result<Relation, Problem> {
    if a.v4 != b.v4 {
        return Err(Problem::Family);
    }
    Ok(if a.start() == b.start() && a.end() == b.end() {
        Relation::Equal
    } else if a.start() <= b.start() && a.end() >= b.end() {
        Relation::Contains
    } else if b.start() <= a.start() && b.end() >= a.end() {
        Relation::Inside
    } else {
        Relation::Separate
    })
}

/// The first `LINES` subnets of a split, in order.
pub fn split(net: &Net, prefix: u32) -> Vec<String> {
    let count = 1usize
        .checked_shl(prefix - net.prefix)
        .map_or(LINES, |n| n.min(LINES));
    // A step of 2^128 only happens for ::/0 into itself, where there is one subnet and no step.
    let step = ones(net.width() - prefix).wrapping_add(1);
    (0..count as u128)
        .map(|i| cidr(net.v4, net.start() + i * step, prefix))
        .collect()
}

/// The fewest prefixes that cover `first..=last` exactly: at most 62 for IPv4 and 254 for IPv6.
pub fn cover(v4: bool, first: u128, last: u128) -> Vec<(u128, u32)> {
    let mut result = Vec::new();
    let mut at = first;
    while at <= last {
        let mut bits = at.trailing_zeros().min(width(v4));
        while ones(bits) > last - at {
            bits -= 1;
        }
        result.push((at, width(v4) - bits));
        let end = at | ones(bits);
        if end >= last {
            break;
        }
        at = end + 1;
    }
    result
}

pub fn range(first: &str, last: &str) -> Result<Vec<String>, Problem> {
    let (v4, a) = address(first)?;
    let (family, b) = address(last)?;
    if v4 != family {
        return Err(Problem::Family);
    }
    if a > b {
        return Err(Problem::Order);
    }
    Ok(cover(v4, a, b)
        .into_iter()
        .map(|(at, p)| cidr(v4, at, p))
        .collect())
}

/// The smallest exact set of prefixes for up to `LINES` lines, IPv4 first.
/// An error carries the line it was found on, or zero when it concerns the whole list.
pub fn summarize(text: &str) -> Result<(Vec<String>, usize), (usize, Problem)> {
    let mut spans = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if clean(line).is_empty() {
            continue;
        }
        if spans.len() == LINES {
            return Err((0, Problem::TooMany));
        }
        let net = network(line, true).map_err(|p| (index + 1, p))?;
        spans.push((!net.v4, net.start(), net.end()));
    }
    if spans.is_empty() {
        return Err((0, Problem::Empty));
    }
    let lines = spans.len();
    spans.sort_unstable();
    let mut merged: Vec<(bool, u128, u128)> = Vec::new();
    for (v6, start, end) in spans {
        match merged.last_mut() {
            // Overlapping or touching.
            Some(last) if last.0 == v6 && start <= last.2.saturating_add(1) => {
                last.2 = last.2.max(end);
            }
            _ => merged.push((v6, start, end)),
        }
    }
    let result = merged
        .into_iter()
        .flat_map(|(v6, start, end)| {
            cover(!v6, start, end)
                .into_iter()
                .map(move |(at, p)| cidr(!v6, at, p))
        })
        .collect();
    Ok((result, lines))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Masks {
    /// IPv4 prefix length, when the input can mean one.
    pub v4: Option<u32>,
    pub v6: Option<u32>,
    /// The input is all zeros or all ones, so it could also be read as a wildcard mask.
    pub ambiguous: bool,
}

/// A prefix length, a netmask or a wildcard mask.
pub fn convert(text: &str) -> Result<Masks, Problem> {
    let text = field(text)?;
    let digits = text.strip_prefix('/').unwrap_or(&text).trim();
    if !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit()) {
        let p = length(false, digits)?;
        return Ok(Masks {
            v4: (p <= 32).then_some(p),
            v6: Some(p),
            ambiguous: false,
        });
    }
    let (v4, value) = bare(&text)?;
    let prefix = match mask_length(v4, value) {
        Err(Problem::Wildcard) => mask_length(v4, !value & ones(width(v4)))?,
        other => other?,
    };
    Ok(Masks {
        v4: v4.then_some(prefix),
        v6: (!v4).then_some(prefix),
        ambiguous: value == 0 || value == ones(width(v4)),
    })
}
