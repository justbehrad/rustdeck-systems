//! Numeric address math only. Never resolve a name, probe a host or enumerate a range.
mod facts;
mod math;
#[cfg(test)]
mod tests;

use math::{LINES, Net, Problem, Relation};
use serde_json::{Value, json};

/// The longest text a list may hold, and the longest JSON carrying two fields.
const LIST: usize = 8000;
const PAIR: usize = 600;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Calculate,
    Contains,
    Split,
    Summarize,
    Range,
    Mask,
}

const MODES: [(&str, Mode); 6] = [
    ("calculate", Mode::Calculate),
    ("contains", Mode::Contains),
    ("split", Mode::Split),
    ("summarize", Mode::Summarize),
    ("range", Mode::Range),
    ("mask", Mode::Mask),
];

/// What the page shows. Everything here is typed by the user and kept in memory only.
#[derive(Default)]
pub(super) struct Tools {
    mode: Mode,
    /// The submitted fields of each mode, in `MODES` order. Empty until first submitted.
    inputs: [Vec<String>; 6],
}

/// Exactly these two string members and nothing else.
fn pair(value: &str, a: &str, b: &str) -> Result<Vec<String>, String> {
    let bad = || "2: The address tool received input it cannot read.".to_string();
    if value.len() > PAIR {
        return Err("2: The address tool input is too long.".into());
    }
    let object: serde_json::Map<String, Value> = serde_json::from_str(value).map_err(|_| bad())?;
    match (
        object.len(),
        object.get(a).and_then(Value::as_str),
        object.get(b).and_then(Value::as_str),
    ) {
        (2, Some(a), Some(b)) => Ok(vec![a.into(), b.into()]),
        _ => Err(bad()),
    }
}

/// Keeps one character past the limit, so that too long a text is still refused.
fn kept(text: &str, limit: usize) -> String {
    text.chars().take(limit + 1).collect()
}

impl Tools {
    pub fn calculate(&mut self, text: &str) {
        self.mode = Mode::Calculate;
        self.inputs[0] = vec![kept(text, math::FIELD)];
    }
    /// `mode` chooses a tool. Every other name submits that tool's fields.
    pub fn action(&mut self, name: &str, value: &str) -> Result<(), String> {
        let unknown = || "2: Unknown address tool.".to_string();
        let find = |n: &str| MODES.iter().find(|m| m.0 == n).map(|m| m.1);
        if name == "mode" {
            self.mode = find(value).ok_or_else(unknown)?;
            return Ok(());
        }
        let mode = find(name).ok_or_else(unknown)?;
        let fields = match mode {
            Mode::Calculate | Mode::Mask => Ok(vec![kept(value, math::FIELD)]),
            Mode::Summarize => Ok(vec![kept(value, LIST)]),
            Mode::Contains => pair(value, "a", "b"),
            Mode::Split => pair(value, "network", "prefix"),
            Mode::Range => pair(value, "first", "last"),
        };
        self.mode = mode;
        match fields {
            Ok(fields) => {
                self.inputs[mode as usize] = fields;
                Ok(())
            }
            Err(error) => {
                // An unreadable request must not leave an older answer on screen.
                self.inputs[mode as usize].clear();
                Err(error)
            }
        }
    }
    pub fn panel(&self, t: &impl Fn(&str, &str) -> String) -> Value {
        let inputs = &self.inputs[self.mode as usize];
        let name = MODES[self.mode as usize].0;
        let mut card = Card {
            t,
            fields: Vec::new(),
            list: Vec::new(),
            note: Vec::new(),
        };
        let result = if inputs.is_empty() {
            Ok(())
        } else {
            card.fill(self.mode, inputs)
        };
        let mut panel = json!({"special":"subnet","mode":name,"inputs":inputs,
            "input":inputs.first().map(String::as_str).unwrap_or_default()});
        match result {
            Err((line, problem)) => {
                let mut text = explain(problem, t);
                if line > 0 {
                    text = format!("{} {line}: {text}", t("Line", "سطر"));
                }
                panel["error"] = json!(text);
            }
            Ok(()) if !inputs.is_empty() => {
                panel["fields"] = json!(card.fields);
                panel["list"] = json!(card.list);
                panel["note"] = json!(card.note.join(" "));
            }
            Ok(()) => {}
        }
        panel
    }
}

struct Card<'a, T: Fn(&str, &str) -> String> {
    t: &'a T,
    fields: Vec<Value>,
    list: Vec<String>,
    note: Vec<String>,
}

impl<T: Fn(&str, &str) -> String> Card<'_, T> {
    /// `ltr` marks addresses and numbers, which read left to right in both languages.
    fn put(&mut self, en: &str, fa: &str, value: impl Into<String>, ltr: bool) {
        self.fields
            .push(json!({"label":(self.t)(en,fa),"value":value.into(),"ltr":ltr}));
    }
    fn add(&mut self, en: &str, fa: &str, value: impl Into<String>) {
        self.put(en, fa, value, true);
    }
    fn say(&mut self, en: &str, fa: &str) {
        self.note.push((self.t)(en, fa));
    }
    fn fill(&mut self, mode: Mode, inputs: &[String]) -> Result<(), (usize, Problem)> {
        let at = |p| (0, p);
        match mode {
            Mode::Calculate => self.calculate(math::network(&inputs[0], false).map_err(at)?),
            Mode::Contains => {
                let a = math::network(&inputs[0], true).map_err(at)?;
                let b = math::network(&inputs[1], true).map_err(at)?;
                let relation = math::relation(&a, &b).map_err(at)?;
                self.add("First", "اولی", a.text());
                self.add("Second", "دومی", b.text());
                let (en, fa, shared) = match relation {
                    Relation::Equal => (
                        "Equal: both are the same range",
                        "برابر: هر دو یک بازه‌اند",
                        Some(a),
                    ),
                    Relation::Contains => (
                        "The first contains the second",
                        "اولی دومی را در بر دارد",
                        Some(b),
                    ),
                    Relation::Inside => (
                        "The first is inside the second",
                        "اولی درون دومی است",
                        Some(a),
                    ),
                    Relation::Separate => (
                        "Separate: no shared address",
                        "جدا: هیچ نشانی مشترکی ندارند",
                        None,
                    ),
                };
                let result = (self.t)(en, fa);
                self.put("Result", "نتیجه", result, false);
                let count = shared.map_or("0".into(), |n| math::power(n.width() - n.prefix));
                self.add("Shared addresses", "نشانی‌های مشترک", count);
                self.say(
                    "Two prefixes never overlap only partly: one holds the other, or they share nothing.",
                    "دو پیشوند هرگز فقط بخشی هم‌پوشانی ندارند: یا یکی دیگری را در بر دارد یا هیچ اشتراکی ندارند.",
                );
            }
            Mode::Split => {
                let net = math::network(&inputs[0], false).map_err(at)?;
                let prefix = math::longer(&net, &inputs[1]).map_err(at)?;
                self.add("Network", "نشانی شبکه", net.text());
                self.add("New prefix", "پیشوند جدید", format!("/{prefix}"));
                self.add(
                    "Number of subnets",
                    "تعداد زیرشبکه‌ها",
                    math::power(prefix - net.prefix),
                );
                self.add(
                    "Addresses in each",
                    "نشانی در هر زیرشبکه",
                    math::power(net.width() - prefix),
                );
                self.list = math::split(&net, prefix);
                if prefix - net.prefix > LINES.trailing_zeros() {
                    self.say(
                        "Only the first 64 subnets are listed.",
                        "فقط ۶۴ زیرشبکهٔ اول فهرست شده‌اند.",
                    );
                }
                if net.start() != net.address {
                    self.host_bits(&net);
                }
            }
            Mode::Summarize => {
                if inputs[0].chars().count() > LIST {
                    return Err(at(Problem::Long));
                }
                let (list, lines) = math::summarize(&inputs[0])?;
                self.add("Lines read", "سطرهای خوانده‌شده", lines.to_string());
                self.add("Prefixes", "تعداد پیشوندها", list.len().to_string());
                self.list = list;
                self.say(
                    "Exactly the addresses entered: nothing is added or left out. Host bits are ignored.",
                    "دقیقاً همان نشانی‌های واردشده: چیزی اضافه یا حذف نمی‌شود. بیت‌های میزبان نادیده گرفته می‌شوند.",
                );
            }
            Mode::Range => {
                let list = math::range(&inputs[0], &inputs[1]).map_err(at)?;
                self.add("Prefixes", "تعداد پیشوندها", list.len().to_string());
                self.list = list;
                self.say(
                    "Both ends are included.",
                    "هر دو سرِ بازه در نظر گرفته شده‌اند.",
                );
            }
            Mode::Mask => {
                let masks = math::convert(&inputs[0]).map_err(at)?;
                if let Some(p) = masks.v4 {
                    self.add("IPv4 prefix", "پیشوند IPv4", format!("/{p}"));
                    self.add(
                        "IPv4 mask",
                        "ماسک IPv4",
                        math::show(true, math::mask(true, p)),
                    );
                    self.add(
                        "Wildcard mask",
                        "ماسک وارونه (wildcard)",
                        math::show(true, math::ones(32 - p)),
                    );
                    self.add("IPv4 addresses", "تعداد نشانی IPv4", math::power(32 - p));
                }
                if let Some(p) = masks.v6 {
                    self.add("IPv6 prefix", "پیشوند IPv6", format!("/{p}"));
                    self.add(
                        "IPv6 mask",
                        "ماسک IPv6",
                        math::show(false, math::mask(false, p)),
                    );
                    self.add("IPv6 addresses", "تعداد نشانی IPv6", math::power(128 - p));
                }
                if masks.ambiguous {
                    self.say(
                        "Read as a network mask. As a wildcard mask it would mean the opposite length.",
                        "به‌عنوان ماسک شبکه خوانده شد. به‌عنوان ماسک وارونه، طول برعکس را می‌دهد.",
                    );
                }
            }
        }
        Ok(())
    }
    fn host_bits(&mut self, net: &Net) {
        let typed = facts::typed(net);
        self.note.push(format!(
            "{} \u{2066}{typed}\u{2069}",
            (self.t)(
                "Host bits were set aside from",
                "بیت‌های میزبان کنار گذاشته شدند از"
            )
        ));
    }
    fn calculate(&mut self, net: Net) {
        let v4 = net.v4;
        let bits = net.width() - net.prefix;
        // Both addresses on a /31 can serve as point-to-point endpoints. A /32 names a host.
        let reserved = u128::from(v4 && net.prefix < 31);
        self.add("Network", "نشانی شبکه", net.text());
        self.add("Mask", "ماسک", math::show(v4, math::mask(v4, net.prefix)));
        if v4 {
            self.add(
                "Wildcard mask",
                "ماسک وارونه (wildcard)",
                math::show(v4, math::ones(bits)),
            );
            self.add(
                "First host",
                "اولین میزبان",
                math::show(v4, net.start() + reserved),
            );
            self.add(
                "Last host",
                "آخرین میزبان",
                math::show(v4, net.end() - reserved),
            );
            let hosts = (math::ones(bits) + 1) - reserved * 2;
            self.add("Host addresses", "تعداد نشانی‌های میزبان", hosts.to_string());
        } else {
            self.add("First address", "اولین نشانی", math::show(v4, net.start()));
            self.add("Last address", "آخرین نشانی", math::show(v4, net.end()));
            self.add("Total addresses", "تعداد کل نشانی‌ها", math::power(bits));
        }
        if reserved == 1 {
            self.add("Broadcast", "نشانی پخشی", math::show(v4, net.end()));
        }
        let (en, fa, rfc) = facts::kind(v4, net.address);
        let mut kind = (self.t)(en, fa);
        if let Some(rfc) = rfc {
            kind = format!("{kind} · \u{2066}RFC {rfc}\u{2069}");
        }
        self.put("Type of this address", "نوع این نشانی", kind, false);
        match facts::zone(&net) {
            facts::Zone::One(zone) => self.add("Reverse DNS zone", "ناحیهٔ DNS معکوس", zone),
            facts::Zone::Within(zone) => {
                self.add("Reverse DNS zone", "ناحیهٔ DNS معکوس", zone);
                self.say(
                    "This prefix has no zone of its own. It belongs to the /24 zone shown; a delegated name (RFC 2317) is chosen by the provider.",
                    "این پیشوند ناحیهٔ مستقلی ندارد و جزو ناحیهٔ ‎/24 نشان‌داده‌شده است. نام واگذارشده (RFC 2317) را ارائه‌دهنده تعیین می‌کند.",
                );
            }
            facts::Zone::Many(first, last, count) => {
                self.add("First reverse DNS zone", "اولین ناحیهٔ DNS معکوس", first);
                self.add("Last reverse DNS zone", "آخرین ناحیهٔ DNS معکوس", last);
                self.add(
                    "Reverse DNS zones",
                    "تعداد ناحیه‌های DNS معکوس",
                    count.to_string(),
                );
            }
        }
        if v4 && net.prefix == 31 {
            self.say(
                "A /31 assumes a point-to-point link with two endpoints.",
                "پیشوند ‎/31 برای پیوند نقطه‌به‌نقطه با دو سر در نظر گرفته می‌شود.",
            );
        } else if !v4 {
            self.say(
                "IPv6 has no broadcast. This count includes every address in the prefix.",
                "در IPv6 نشانی پخشی وجود ندارد. شمارش شامل تمام نشانی‌های پیشوند است.",
            );
        } else {
            self.say(
                "Host counts reflect the prefix only. Local reservations may reduce availability.",
                "تعداد میزبان فقط از پیشوند محاسبه می‌شود. نشانی‌های رزروشده ممکن است تعداد قابل استفاده را کاهش دهند.",
            );
        }
    }
}

fn explain(problem: Problem, t: &impl Fn(&str, &str) -> String) -> String {
    match problem {
        Problem::Empty => t("Fill in every box.", "همهٔ کادرها را پر کنید."),
        Problem::Long => t("This text is too long.", "این متن بیش از حد طولانی است."),
        Problem::Address => t(
            "This is not a complete IPv4 or IPv6 address. Write IPv4 as four numbers from 0 to 255 without leading zeros.",
            "این نشانی کامل IPv4 یا IPv6 نیست. IPv4 را با چهار عدد از ۰ تا ۲۵۵ و بدون صفر اضافه در ابتدا بنویسید.",
        ),
        Problem::Name => t(
            "Names are not looked up. Enter a numeric address.",
            "نام‌ها جست‌وجو نمی‌شوند. نشانی عددی وارد کنید.",
        ),
        Problem::Zone => t(
            "Remove the zone part after %.",
            "بخش ناحیه پس از % را حذف کنید.",
        ),
        Problem::NeedPrefix => t(
            "Add a prefix, for example /24 for IPv4 or /64 for IPv6.",
            "پیشوند را اضافه کنید، مثلاً ‎/24 برای IPv4 یا ‎/64 برای IPv6.",
        ),
        Problem::NoPrefix => t(
            "Enter the address alone, without a prefix.",
            "فقط نشانی را بدون پیشوند وارد کنید.",
        ),
        Problem::Prefix(32) => t(
            "An IPv4 prefix is 0–32, or a mask such as 255.255.255.0.",
            "پیشوند IPv4 از ۰ تا ۳۲ است، یا ماسکی مانند 255.255.255.0.",
        ),
        Problem::Prefix(_) => t("An IPv6 prefix is 0–128.", "پیشوند IPv6 از ۰ تا ۱۲۸ است."),
        Problem::Holes => t(
            "This mask is not contiguous: its one bits must all come before its zero bits.",
            "این ماسک پیوسته نیست: همهٔ بیت‌های یک باید پیش از بیت‌های صفر باشند.",
        ),
        Problem::Wildcard => t(
            "This looks like a wildcard mask. Enter the network mask or the prefix instead.",
            "این به ماسک وارونه (wildcard) شبیه است. به‌جای آن ماسک شبکه یا پیشوند را وارد کنید.",
        ),
        Problem::Family => t(
            "Use two IPv4 or two IPv6 entries, not one of each.",
            "هر دو ورودی باید IPv4 یا هر دو IPv6 باشند.",
        ),
        Problem::Order => t(
            "The first address is after the last one. Swap them.",
            "نشانی اول پس از نشانی آخر است. جای آن‌ها را عوض کنید.",
        ),
        Problem::Shorter(current) => format!(
            "{} \u{2066}/{current}\u{2069}.",
            t(
                "The new prefix cannot be shorter than",
                "پیشوند جدید نمی‌تواند کوتاه‌تر از این باشد:"
            )
        ),
        Problem::TooMany => t("Enter at most 64 lines.", "حداکثر ۶۴ سطر وارد کنید."),
        Problem::Form => t(
            "Write the prefix after a slash, for example 192.0.2.0/24.",
            "پیشوند را پس از ممیز بنویسید، مثلاً 192.0.2.0/24.",
        ),
    }
}
