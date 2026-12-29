//! Compiled bilingual catalog. The UI, console and URI launcher share these entries.
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    pub id: &'static str,
    pub route: &'static str,
    pub category: &'static str,
    pub kind: &'static str,
    pub suffix: Option<&'static str>,
    pub en: &'static str,
    pub fa: &'static str,
    pub hardware: &'static str,
    pub min_build: Option<u32>,
    alias: [&'static str; 2],
    breadcrumb: [&'static str; 2],
    requirements: [&'static str; 2],
}

impl Entry {
    pub fn title(&self, fa: bool) -> &'static str {
        if fa { self.fa } else { self.en }
    }
    pub fn path(&self, fa: bool) -> String {
        self.breadcrumb[fa as usize].to_owned()
    }
    pub fn aliases(&self, fa: bool) -> &'static str {
        self.alias[fa as usize]
    }
    pub fn requirement(&self, fa: bool) -> &'static str {
        self.requirements[fa as usize]
    }
    pub fn method(&self, fa: bool) -> &'static str {
        match (self.kind, fa) {
            ("direct", false) => "Edit here",
            ("direct", true) => "ویرایش مستقیم",
            ("info", false) => "Read only",
            ("info", true) => "فقط نمایش",
            ("link", false) => "Open in Windows",
            ("link", true) => "باز کردن در ویندوز",
            ("manual", false) => "Copy path",
            ("manual", true) => "کپی مسیر",
            (_, false) => "Navigate",
            (_, true) => "رفتن به صفحه",
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

pub fn entries() -> &'static [Entry] {
    ENTRIES
}

pub fn find(id: &str) -> Option<&'static Entry> {
    entries().iter().find(|e| e.id == id)
}

/// Resolve only catalog routes; never treat arbitrary input as a URI.
pub fn link_for_route(route: &str) -> Option<&'static Entry> {
    entries()
        .iter()
        .find(|e| e.kind == "link" && e.route == route)
}

pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut space = false;
    for ch in input.chars().flat_map(char::to_lowercase) {
        let c = match ch {
            'ك' => 'ک',
            'ي' | 'ى' => 'ی',
            'ۀ' => 'ه',
            '۰'..='۹' => char::from(b'0' + (ch as u32 - '۰' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (ch as u32 - '٠' as u32) as u8),
            '\u{640}' | '\u{64b}'..='\u{65f}' | '\u{200e}' | '\u{200f}' => continue,
            c if c.is_alphanumeric() => c,
            _ => {
                space = !out.is_empty();
                continue;
            }
        };
        if space {
            out.push(' ');
            space = false;
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub entry: &'static Entry,
    pub reason: String,
    pub value: Option<u32>,
    rank: usize,
}

const REASONS: [(&str, &str); 6] = [
    ("Exact title", "عنوان یکسان"),
    ("Also called", "نام دیگر"),
    ("Word prefix", "آغاز واژه"),
    ("All words", "همهٔ واژه‌ها"),
    ("Partial match", "تطبیق جزئی"),
    ("Suggested value", "مقدار پیشنهادی"),
];

impl Hit {
    pub fn reason(&self, fa: bool) -> String {
        let pair = REASONS[self.rank];
        if fa { pair.1 } else { pair.0 }.to_owned()
    }
    pub fn is_partial(&self) -> bool {
        self.rank == 4
    }
}

struct Index {
    names: [String; 2],
    aliases: Vec<String>,
    words: String,
}
impl Index {
    fn new(e: &Entry) -> Self {
        let names = [normalize(e.en), normalize(e.fa)];
        let aliases: Vec<_> = e
            .alias
            .iter()
            .flat_map(|s| s.split(','))
            .map(normalize)
            .collect();
        let words = format!(
            "{} {} {} {} {}",
            names.join(" "),
            aliases.join(" "),
            normalize(e.id),
            normalize(e.breadcrumb[0]),
            normalize(e.breadcrumb[1])
        );
        Self {
            names,
            aliases,
            words,
        }
    }
    fn rank(&self, q: &str, tokens: &[&str]) -> Option<usize> {
        if self.names.iter().any(|x| x == q) {
            Some(0)
        } else if self.aliases.iter().any(|x| x == q) {
            Some(1)
        } else if tokens.iter().all(|q| {
            self.names
                .iter()
                .chain(&self.aliases)
                .any(|s| s.split_whitespace().any(|word| word.starts_with(q)))
        }) {
            Some(2)
        } else if tokens
            .iter()
            .all(|q| self.words.split_whitespace().any(|word| word == *q))
        {
            Some(3)
        } else if tokens.iter().all(|q| self.words.contains(q)) {
            Some(4)
        } else {
            None
        }
    }
}
static INDEX: LazyLock<Vec<Index>> = LazyLock::new(|| entries().iter().map(Index::new).collect());

pub fn search(query: &str) -> Vec<Hit> {
    let q = normalize(query);
    if q.is_empty() {
        return Vec::new();
    }
    if let Some((name, n)) = q.rsplit_once(' ')
        && matches!(
            name,
            "volume" | "output volume" | "صدا" | "حجم صدا" | "بلندی صدا"
        )
        && !query.contains(['-', '−', '.', '٫', ','])
        && let Ok(v @ 0..=100) = n.parse()
    {
        return vec![Hit {
            entry: find("audio.volume").expect("required setting"),
            reason: REASONS[5].0.to_owned(),
            rank: 5,
            value: Some(v),
        }];
    }
    let tokens: Vec<_> = q.split_whitespace().collect();
    let mut hits: Vec<_> = entries()
        .iter()
        .zip(INDEX.iter())
        .filter_map(|(entry, index)| {
            index.rank(&q, &tokens).map(|rank| Hit {
                entry,
                reason: REASONS[rank].0.to_owned(),
                value: None,
                rank,
            })
        })
        .collect();
    hits.sort_by_key(|h| {
        (
            h.rank,
            match h.entry.kind {
                "direct" => 0,
                "link" => 1,
                "nav" => 2,
                "info" => 3,
                _ => 4,
            },
        )
    });
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn registry_is_closed_and_bilingual() {
        let mut ids = BTreeSet::new();
        let mut links = BTreeSet::new();
        let mut routes = BTreeSet::new();
        for entry in entries() {
            assert!(ids.insert(entry.id));
            assert_eq!(find(entry.category).unwrap().kind, "nav");
            for fa in [false, true] {
                assert!(
                    !entry.title(fa).is_empty()
                        && !entry.path(fa).is_empty()
                        && !entry.aliases(fa).is_empty()
                );
                assert!(
                    search(entry.title(fa))
                        .iter()
                        .any(|h| h.entry.id == entry.id),
                    "{}",
                    entry.id
                )
            }
            if let Some(s) = entry.suffix {
                assert!(links.insert(s));
                assert!(routes.insert(entry.route));
                assert!(
                    s.chars()
                        .all(|c| c.is_ascii_lowercase() || c == '-' || c.is_ascii_digit())
                );
                assert_eq!(link_for_route(entry.route), Some(entry))
            }
        }
        let count = |kind: &str| entries().iter().filter(|e| e.kind == kind).count();
        assert_eq!(
            (
                count("nav"),
                count("direct"),
                count("manual"),
                count("info")
            ),
            (19, 90, 4, 7)
        );
        assert_eq!(links.len(), 179);
        for id in [
            "windowsupdate-action",
            "windowsupdate-seekerondemand",
            "maps-downloadmaps",
            "signinoptions-launchfingerprintenrollment",
            "windowsupdate-restartoptions",
        ] {
            assert!(!links.contains(id));
        }
        assert_eq!(
            link_for_route("devices/mouse").unwrap().suffix,
            Some("mousetouchpad")
        );
        assert!(find("missing").is_none());
    }

    #[test]
    fn normalized_search_examples() {
        for q in ["ماوس", "موس", "mouse speed", "  Mouse    SPEED "] {
            assert_eq!(search(q)[0].entry.id, "mouse.speed");
        }
        for q in ["scroll", "اسکرول", "چرخ", "اسكرول"] {
            assert_eq!(
                search(q)
                    .iter()
                    .take(2)
                    .map(|h| h.entry.id)
                    .collect::<Vec<_>>(),
                ["mouse.lines", "mouse.chars"]
            );
        }
        assert_eq!(
            search("میکروفون")
                .iter()
                .take(2)
                .map(|h| h.entry.id)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["sound-defaultinputproperties", "privacy-microphone"])
        );
        for q in ["مرورگر پیش فرض", "مرورگر پيش‌فرض", "default browser"] {
            assert_eq!(search(q)[0].entry.id, "defaultapps");
        }
        for (q, id) in [
            ("mouse acceleration", "mouse.precision"),
            ("شتاب ماوس", "mouse.precision"),
            ("scroll inactive windows", "mouse.hoverScroll"),
            ("background", "personalization-background"),
            ("پس زمینه", "personalization-background"),
            ("screen saver", "system.screenSaverDelay"),
            ("محافظ صفحه", "system.screenSaverDelay"),
            ("shift 5 times", "accessibility.stickyShortcut"),
            ("پیام استیکی کیز", "accessibility.stickyShortcut"),
            ("اسکرین سیور", "system.screenSaverDelay"),
        ] {
            assert_eq!(search(q)[0].entry.id, id, "{q}");
        }
        for q in ["volume 32", "صدا ۳۲", "صدا ٣٢"] {
            let result = &search(q)[0];
            assert_eq!((result.entry.id, result.value), ("audio.volume", Some(32)));
        }
        for q in ["volume -20", "volume 200", "volume 5.2"] {
            assert!(search(q).iter().all(|h| h.value.is_none()));
        }
        assert!(search("zxq123456").is_empty());
    }
}
