//! Findings about the selected adapter from one local reading. No network requests.
//! Each finding says what was observed, what it means, how sure that is, and one safe next step.
use super::facts::{self, State, Text};
use super::format_number;
use crate::{
    pages::{btn, group, row},
    state::App,
};
use serde_json::{Value, json};

/// Ordered by how urgent it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Level {
    /// The connection cannot work as it is.
    Problem,
    /// Something probably limits it.
    Check,
    /// Useful to know, often intended.
    Note,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sure {
    Certain,
    Likely,
    Possible,
}
#[derive(Debug)]
pub(super) struct Finding {
    pub id: &'static str,
    area: &'static str,
    pub level: Level,
    pub sure: Sure,
    pub title: String,
    seen: String,
    means: String,
    /// Addresses and names. Shown on this page only, never part of a report.
    technical: String,
    action: &'static str,
    label: String,
}

/// One reading of this computer.
pub(super) struct Reading<'a> {
    pub adapter: &'a Value,
    pub all: &'a [Value],
    /// The connection Windows prefers, or null.
    pub profile: &'a Value,
    /// Seconds since the reading.
    pub age: u64,
}

pub(super) const STALE: u64 = 60;

/// What the checks look at, in reading order.
const AREAS: [(&str, &str, &str); 8] = [
    ("link", "link", "لینک"),
    ("address", "addresses", "نشانی‌ها"),
    ("gateway", "gateway", "دروازه"),
    ("dns", "DNS", "DNS"),
    ("mtu", "packet size", "اندازهٔ بسته"),
    ("errors", "errors", "خطاها"),
    ("route", "route priority", "اولویت مسیر"),
    (
        "internet",
        "internet state and cost",
        "وضعیت اینترنت و هزینه",
    ),
];

fn is_known(r: &Reading, area: &str) -> bool {
    let a = r.adapter;
    match area {
        "link" => State::of(a) != State::Unknown,
        "address" => a["addresses"].is_array(),
        "gateway" => a["gateway"].is_array(),
        "dns" => a["dns"].is_array() && a["dns_settings"].is_object(),
        "mtu" => facts::mtu(a).is_some(),
        "errors" => a["rx_errors"].is_u64() && a["rx_packets"].is_u64(),
        "route" => a["routes"].is_array(),
        _ => is_preferred(r) && r.profile["level"] != "unknown",
    }
}

fn is_preferred(r: &Reading) -> bool {
    r.profile["id"].is_string() && r.profile["id"] == r.adapter["id"]
}

pub(super) fn percent(share: f64, t: Text) -> String {
    let text = if share == 0. {
        "0".into()
    } else if share < 0.01 {
        "<0.01".into()
    } else {
        format!("{share:.2}")
    };
    t(&format!("{text}%"), &format!("{text}٪"))
}

/// Missing observations never become findings. They are listed as not reported instead.
pub(super) fn findings(r: &Reading, t: Text) -> Vec<Finding> {
    let mut found = Vec::new();
    if r.age > STALE {
        let minutes = (r.age / 60).to_string();
        found.push(Finding {
            id: "health-old",
            area: "",
            level: Level::Check,
            sure: Sure::Certain,
            title: t("This reading is old", "این اطلاعات قدیمی است"),
            seen: t(
                &format!("It was taken {minutes} min ago."),
                &format!("{minutes} دقیقه پیش خوانده شده است."),
            ),
            means: t(
                "The connection may have changed since then.",
                "ممکن است اتصال از آن زمان تغییر کرده باشد.",
            ),
            technical: String::new(),
            action: "net:reload",
            label: t("Read again", "خواندن دوباره"),
        });
    }
    match State::of(r.adapter) {
        State::Connected => {
            address_findings(r, t, &mut found);
            gateway_findings(r, t, &mut found);
            dns_findings(r, t, &mut found);
            link_findings(r, t, &mut found);
            route_findings(r, t, &mut found);
            internet_findings(r, t, &mut found);
        }
        State::Unknown => {}
        state => found.push(no_link(r, state, t)),
    }
    found.sort_by_key(|f| f.level);
    found
}

/// The adapter carries nothing. Only a problem when no other adapter does either.
fn no_link(r: &Reading, state: State, t: Text) -> Finding {
    let a = r.adapter;
    let again = || ("net:reload", t("Check again", "بررسی دوباره"));
    // Wi-Fi Direct and similar helpers look wireless, but nobody connects them by hand.
    let own = !facts::is_layered(a);
    let kind = a["kind"].as_str().filter(|_| own);
    let bluetooth = a["medium"] == "bluetooth";
    let (id, title, seen, means, (action, label)) = match state {
        State::TurnedOff => (
            "health-disabled",
            t("This adapter is turned off", "این آداپتور خاموش است"),
            t(
                "Windows lists it as disabled.",
                "ویندوز آن را غیرفعال گزارش می‌کند.",
            ),
            t(
                "It joins no network until it is turned on again. That needs administrator rights, so it is done in Windows Settings.",
                "تا روشن نشود به هیچ شبکه‌ای وصل نمی‌شود. روشن کردن آن به دسترسی مدیر نیاز دارد و در تنظیمات ویندوز انجام می‌شود.",
            ),
            (
                "open:network-advancedsettings",
                t("Open in Windows", "باز کردن در ویندوز"),
            ),
        ),
        State::Disconnected if kind == Some("Wi-Fi") => (
            "health-media",
            t(
                "Not connected to a wireless network",
                "به هیچ شبکهٔ بی‌سیمی وصل نیست",
            ),
            t(
                "The adapter is on, but it has no wireless link.",
                "آداپتور روشن است، ولی لینک بی‌سیم ندارد.",
            ),
            t(
                "Choose a network in Windows. Distance, airplane mode or a router without power can also be the cause.",
                "در ویندوز یک شبکه انتخاب کنید. فاصله، حالت هواپیما یا خاموش بودن روتر هم می‌تواند علت باشد.",
            ),
            ("open:network-wifi", t("Choose a network", "انتخاب شبکه")),
        ),
        State::Disconnected if kind == Some("Cellular") => (
            "health-media",
            t(
                "Not connected to a mobile network",
                "به شبکهٔ همراه وصل نیست",
            ),
            t(
                "The adapter is on, but it has no mobile link.",
                "آداپتور روشن است، ولی به شبکهٔ همراه راه ندارد.",
            ),
            t(
                "Check the SIM, the signal and airplane mode in Windows.",
                "سیم‌کارت، سیگنال و حالت هواپیما را در ویندوز بررسی کنید.",
            ),
            (
                "open:network-cellular",
                t("Open in Windows", "باز کردن در ویندوز"),
            ),
        ),
        State::Disconnected if kind == Some("Ethernet") && !bluetooth => (
            "health-media",
            t("No cable signal", "سیگنالی از کابل نیست"),
            t(
                "The adapter is on, but nothing answers on its cable.",
                "آداپتور روشن است، ولی از کابل پاسخی نمی‌گیرد.",
            ),
            t(
                "Check both ends of the cable and that the router or switch has power.",
                "دو سر کابل و روشن بودن روتر یا سوییچ را بررسی کنید.",
            ),
            again(),
        ),
        State::Disconnected => (
            "health-media",
            t("Not connected", "وصل نیست"),
            t(
                "Windows reports no connection on this adapter.",
                "ویندوز روی این آداپتور اتصالی گزارش نمی‌کند.",
            ),
            if bluetooth {
                t(
                    "This is normal unless another device shares its internet over Bluetooth.",
                    "تا وقتی دستگاه دیگری اینترنت خود را با بلوتوث به اشتراک نگذارد، این حالت طبیعی است.",
                )
            } else {
                t(
                    "This is normal while the program or service that uses it is not running.",
                    "تا وقتی برنامه یا سرویس مربوط به آن اجرا نشده باشد، این حالت طبیعی است.",
                )
            },
            again(),
        ),
        _ => (
            "health-not-ready",
            t("The adapter is not ready", "آداپتور آماده نیست"),
            match a["oper"].as_str() {
                Some("dormant") => t(
                    "It waits for an event, such as a sign-in or a call.",
                    "منتظر یک رویداد مانند ورود به شبکه یا برقراری تماس است.",
                ),
                Some("lower_down") => t(
                    "Another adapter that it depends on is down.",
                    "آداپتور دیگری که به آن وابسته است قطع است.",
                ),
                Some("not_present") => t(
                    "A part of the device is missing.",
                    "بخشی از دستگاه در دسترس نیست.",
                ),
                _ => t(
                    "Windows reports it as down and gives no reason.",
                    "ویندوز آن را قطع گزارش می‌کند و علتی نمی‌گوید.",
                ),
            },
            t(
                "It carries no traffic right now. Reconnect the device or wait a moment, then check again.",
                "اکنون ترافیکی از آن نمی‌گذرد. دستگاه را دوباره وصل کنید یا کمی صبر کنید و دوباره بررسی کنید.",
            ),
            again(),
        ),
    };
    let alone = !r.all.iter().any(|a| a["up"] == true);
    Finding {
        id,
        area: "link",
        level: if alone { Level::Problem } else { Level::Check },
        sure: Sure::Certain,
        title,
        seen,
        means,
        technical: String::new(),
        action,
        label,
    }
}

fn labels(rows: &[&Value]) -> String {
    let rows = rows.iter().filter_map(|r| r["address"].as_str());
    rows.collect::<Vec<_>>().join("\n")
}

/// Virtual adapters often work without a server or gateway, so the same reading means less there.
fn weight(a: &Value, level: Level) -> Level {
    if facts::is_layered(a) {
        Level::Note
    } else {
        level
    }
}

fn address_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    let a = r.adapter;
    let (Some(v4), Some(v6)) = (facts::addresses(a, 4), facts::addresses(a, 6)) else {
        return;
    };
    let (usable4, usable6) = (
        facts::routable(a, 4).unwrap_or_default(),
        facts::routable(a, 6).unwrap_or_default(),
    );
    let all: Vec<_> = v4.iter().chain(&v6).copied().collect();
    let again = || ("net:reload", t("Check again", "بررسی دوباره"));
    let show = || ("net:1", t("Show addresses", "نمایش نشانی‌ها"));
    let mut add = |id, level, sure, title, seen, means, rows: &[&Value], step: (_, _)| {
        found.push(Finding {
            id,
            area: "address",
            level,
            sure,
            title,
            seen,
            means,
            technical: labels(rows),
            action: step.0,
            label: step.1,
        });
    };
    let in_state = |state: &str| -> Vec<&Value> {
        all.iter()
            .filter(|x| x["state"] == state)
            .copied()
            .collect()
    };
    let duplicates = in_state("duplicate");
    if !duplicates.is_empty() {
        add(
            "health-duplicate",
            Level::Problem,
            Sure::Certain,
            t(
                "Another device uses the same address",
                "دستگاه دیگری همین نشانی را دارد",
            ),
            t(
                "Windows found a duplicate of an address.",
                "ویندوز تکراری بودن یک نشانی را تشخیص داده است.",
            ),
            t(
                "Windows does not use a duplicate address, so connections can fail. Change it on one of the two devices or return to automatic addresses.",
                "ویندوز از نشانی تکراری استفاده نمی‌کند و اتصال می‌تواند از کار بیفتد. نشانی یکی از دو دستگاه را عوض کنید یا به نشانی خودکار برگردید.",
            ),
            &duplicates,
            show(),
        );
    }
    let tentative = in_state("tentative");
    if !tentative.is_empty() {
        add(
            "health-tentative",
            Level::Note,
            Sure::Certain,
            t(
                "An address is still being checked",
                "یک نشانی هنوز در حال بررسی است",
            ),
            t(
                "Windows is testing whether another device already uses it.",
                "ویندوز بررسی می‌کند که دستگاه دیگری از آن استفاده نکند.",
            ),
            t(
                "This normally ends a few seconds after connecting.",
                "این کار معمولاً چند ثانیه پس از اتصال تمام می‌شود.",
            ),
            &tentative,
            again(),
        );
    }
    let own = facts::self_assigned(a);
    if all.is_empty() {
        add(
            "health-no-address",
            weight(a, Level::Problem),
            Sure::Certain,
            t("No IP address", "نشانی IP ندارد"),
            t(
                "The link is up, but there is no IPv4 or IPv6 address.",
                "لینک برقرار است، ولی نشانی IPv4 یا IPv6 وجود ندارد.",
            ),
            t(
                "Programs cannot use this connection yet. An address normally arrives within seconds after connecting.",
                "برنامه‌ها هنوز نمی‌توانند از این اتصال استفاده کنند. نشانی معمولاً چند ثانیه پس از اتصال می‌رسد.",
            ),
            &[],
            again(),
        );
    } else if !own.is_empty() {
        let works = !usable6.is_empty();
        add(
            "health-self-assigned",
            weight(a, if works { Level::Check } else { Level::Problem }),
            Sure::Likely,
            t(
                "The network gave no IPv4 address",
                "شبکه نشانی IPv4 نداده است",
            ),
            t(
                "Windows picked a private 169.254 address itself.",
                "ویندوز خودش یک نشانی خصوصی 169.254 انتخاب کرده است.",
            ),
            {
                let off = a["dhcp"] == false;
                let cause = if off {
                    t(
                        "Automatic IPv4 addresses (DHCP) are off and none was entered by hand.",
                        "نشانی خودکار IPv4 (DHCP) خاموش است و نشانی دستی هم وارد نشده است.",
                    )
                } else {
                    t("No DHCP server answered.", "هیچ سرور DHCP پاسخ نداده است.")
                };
                let effect = if works {
                    t(
                        "IPv4 reaches only devices on this link. IPv6 has a usable address, so some sites can open while others do not.",
                        "IPv4 فقط به دستگاه‌های همین لینک می‌رسد. IPv6 نشانی قابل استفاده دارد، پس ممکن است بعضی سایت‌ها باز شوند و بعضی نه.",
                    )
                } else if off {
                    t(
                        "This adapter reaches only devices on this link. Turn on automatic addresses in Windows if you expect internet here.",
                        "این آداپتور فقط به دستگاه‌های همین لینک می‌رسد. اگر این‌جا اینترنت انتظار دارید، نشانی خودکار را در ویندوز روشن کنید.",
                    )
                } else {
                    t(
                        "This adapter reaches only devices on this link. Reconnect or restart the router, then check again.",
                        "این آداپتور فقط به دستگاه‌های همین لینک می‌رسد. دوباره وصل شوید یا روتر را از نو راه‌اندازی کنید و بعد بررسی کنید.",
                    )
                };
                format!("{cause} {effect}")
            },
            &own,
            again(),
        );
    } else if usable4.is_empty()
        && usable6.is_empty()
        && duplicates.is_empty()
        && tentative.is_empty()
    {
        add(
            "health-link-local",
            weight(a, Level::Problem),
            Sure::Likely,
            t("Only a local address", "فقط نشانی محلی"),
            t(
                "Every address of this adapter works on this link only.",
                "همهٔ نشانی‌های این آداپتور فقط روی همین لینک کار می‌کنند.",
            ),
            t(
                "No router or DHCP server gave it an address. Reconnect or restart the router, then check again.",
                "هیچ روتر یا سرور DHCP به آن نشانی نداده است. دوباره وصل شوید یا روتر را از نو راه‌اندازی کنید و بعد بررسی کنید.",
            ),
            &all,
            again(),
        );
    }
    for (name, rows) in [("IPv4", &usable4), ("IPv6", &usable6)] {
        if !rows.is_empty() && rows.iter().all(|x| facts::is_aging(x)) {
            add(
                if name == "IPv4" {
                    "health-expiring-4"
                } else {
                    "health-expiring-6"
                },
                Level::Check,
                Sure::Certain,
                t(
                    &format!("The {name} address is no longer current"),
                    &format!("اعتبار نشانی {name} تمام شده یا رو به پایان است"),
                ),
                t(
                    &format!("Windows marks every {name} address as deprecated or expired."),
                    &format!("ویندوز همهٔ نشانی‌های {name} را منسوخ یا منقضی گزارش می‌کند."),
                ),
                t(
                    "New connections avoid such an address. The router or DHCP server normally renews it in time.",
                    "اتصال‌های تازه از چنین نشانی‌ای استفاده نمی‌کنند. روتر یا سرور DHCP معمولاً آن را به‌موقع تمدید می‌کند.",
                ),
                rows,
                again(),
            );
        }
    }
    if !usable4.is_empty() && usable6.is_empty() {
        add(
            "health-ipv4-only",
            Level::Note,
            Sure::Certain,
            t("IPv4 only", "فقط IPv4"),
            if a["ipv6_enabled"] == false {
                t(
                    "IPv6 is turned off on this adapter.",
                    "IPv6 روی این آداپتور خاموش است.",
                )
            } else {
                t(
                    "There is no IPv6 address beyond this link.",
                    "نشانی IPv6 فراتر از این لینک وجود ندارد.",
                )
            },
            t(
                "Most sites still work over IPv4, so nothing needs to change.",
                "بیشتر سایت‌ها همچنان با IPv4 کار می‌کنند و تغییری لازم نیست.",
            ),
            &[],
            show(),
        );
    } else if v4.is_empty() && !usable6.is_empty() {
        add(
            "health-ipv6-only",
            Level::Note,
            Sure::Certain,
            t("IPv6 only", "فقط IPv6"),
            t("There is no IPv4 address.", "نشانی IPv4 وجود ندارد."),
            t(
                "Sites that offer only IPv4 open if your provider translates them. Some providers do this on purpose.",
                "سایت‌هایی که فقط IPv4 دارند زمانی باز می‌شوند که ارائه‌دهندهٔ اینترنت آن‌ها را ترجمه کند. بعضی ارائه‌دهنده‌ها عمداً چنین‌اند.",
            ),
            &[],
            show(),
        );
    }
}

fn gateway_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    let a = r.adapter;
    let layered = facts::is_layered(a);
    for (id, name, family) in [
        ("health-gateway-4", "IPv4", 4),
        ("health-gateway-6", "IPv6", 6),
    ] {
        let mut rows = facts::routable(a, family).unwrap_or_default();
        rows.retain(|x| !facts::is_unique_local(x));
        if rows.is_empty() || facts::has_default_route(a, family) != Some(false) {
            continue;
        }
        found.push(Finding {
            id,
            area: "gateway",
            level: weight(a, Level::Check),
            sure: Sure::Likely,
            title: t(
                &format!("No {name} gateway"),
                &format!("دروازهٔ {name} ندارد"),
            ),
            seen: t(
                &format!("There is an {name} address, but no default gateway for it."),
                &format!("نشانی {name} وجود دارد، ولی دروازهٔ پیش‌فرضی برای آن ثبت نشده است."),
            ),
            means: if layered {
                t(
                    "This is normal for VPNs and virtual adapters that serve only some networks.",
                    "در VPN و آداپتور مجازی که فقط به بعضی شبکه‌ها می‌رسد، این حالت طبیعی است.",
                )
            } else {
                t(
                    &format!("{name} traffic of this adapter stays in the local network. Check the gateway if you expect internet here."),
                    &format!("ترافیک {name} این آداپتور در شبکهٔ محلی می‌ماند. اگر این‌جا اینترنت انتظار دارید، دروازه را بررسی کنید."),
                )
            },
            technical: String::new(),
            action: "net:1",
            label: t("Show addresses", "نمایش نشانی‌ها"),
        });
    }
    let distant = facts::distant_gateways(a);
    if !distant.is_empty() {
        found.push(Finding {
            id: "health-gateway-distant",
            area: "gateway",
            level: Level::Check,
            sure: Sure::Likely,
            title: t(
                "The gateway is outside the local network",
                "دروازه بیرون از شبکهٔ محلی است",
            ),
            seen: t(
                "No network of this adapter contains the gateway address.",
                "هیچ شبکه‌ای از این آداپتور نشانی دروازه را در بر نمی‌گیرد.",
            ),
            means: t(
                "Windows may not reach it. The usual cause is a wrong address, subnet mask or gateway.",
                "ممکن است ویندوز به آن نرسد. علت معمول، اشتباه بودن نشانی، ماسک زیرشبکه یا دروازه است.",
            ),
            technical: distant.join("\n"),
            action: "net:1",
            label: t("Show addresses", "نمایش نشانی‌ها"),
        });
    }
}

/// Automatic, set by hand, or set for the current network profile.
pub(super) fn dns_source(a: &Value, half: &str, t: Text) -> String {
    match a["dns_settings"][half]["source"].as_str() {
        Some("automatic") => t("automatic", "خودکار"),
        Some("profile") => t("set for this network", "ویژهٔ این شبکه"),
        Some(_) => t("set by hand", "دستی"),
        None => t("not reported", "گزارش نشده"),
    }
}
pub(super) fn dns_sources(a: &Value, t: Text) -> String {
    let (v4, v6) = (dns_source(a, "ipv4", t), dns_source(a, "ipv6", t));
    if v4 == v6 {
        v4
    } else {
        format!("IPv4 {v4} · IPv6 {v6}")
    }
}

fn dns_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    let a = r.adapter;
    let mut add = |id, level, sure, title, seen, means, technical| {
        found.push(Finding {
            id,
            area: "dns",
            level,
            sure,
            title,
            seen,
            means,
            technical,
            action: "net:1",
            label: t("Show DNS", "نمایش DNS"),
        });
    };
    if let Some(servers) = facts::dns(a) {
        let leaves = [4, 6]
            .iter()
            .any(|family| facts::has_default_route(a, *family) == Some(true));
        let text = |rows: Vec<&std::net::IpAddr>| {
            let rows: Vec<_> = rows.iter().map(|ip| ip.to_string()).collect();
            rows.join("\n")
        };
        if servers.is_empty() && leaves {
            add(
                "health-dns-missing",
                weight(a, Level::Check),
                Sure::Likely,
                t("No DNS server", "سرور DNS ندارد"),
                if facts::list(a, "dns").is_empty() {
                    t(
                        "Windows lists no DNS server for this adapter.",
                        "ویندوز هیچ سرور DNS برای این آداپتور نشان نمی‌دهد.",
                    )
                } else {
                    t(
                        "Windows lists only its placeholder addresses, which stand for no server.",
                        "ویندوز فقط نشانی‌های جایگزین خودش را نشان می‌دهد که به معنای نبود سرور است.",
                    )
                },
                t(
                    "Site names cannot be looked up through this adapter. Windows can still use the servers of another one.",
                    "نام سایت‌ها از راه این آداپتور پیدا نمی‌شود. ویندوز همچنان می‌تواند از سرورهای آداپتور دیگری استفاده کند.",
                ),
                String::new(),
            );
        }
        let private: Vec<_> = servers
            .iter()
            .filter(|ip| facts::is_private_link(ip))
            .collect();
        if !private.is_empty() {
            add(
                "health-dns-private",
                Level::Check,
                Sure::Possible,
                t(
                    "A DNS server has a private 169.254 address",
                    "یک سرور DNS نشانی خصوصی 169.254 دارد",
                ),
                t(
                    "Such addresses work on this link only.",
                    "چنین نشانی‌هایی فقط روی همین لینک کار می‌کنند.",
                ),
                t(
                    "Homes and offices rarely have a DNS server there, cloud computers sometimes do. If site names fail, check this entry.",
                    "در خانه و اداره به‌ندرت سرور DNS چنین نشانی‌ای دارد، ولی در رایانه‌های ابری دیده می‌شود. اگر نام سایت‌ها پیدا نمی‌شود، این مورد را بررسی کنید.",
                ),
                text(private),
            );
        }
        let loopback: Vec<_> = servers.iter().filter(|ip| ip.is_loopback()).collect();
        if !loopback.is_empty() {
            add(
                "health-dns-loopback",
                Level::Note,
                Sure::Certain,
                t(
                    "DNS goes to this computer",
                    "درخواست‌های DNS به همین رایانه می‌رسد",
                ),
                t(
                    "A DNS server address belongs to this computer itself.",
                    "نشانی یکی از سرورهای DNS متعلق به همین رایانه است.",
                ),
                t(
                    "A local program has to answer, such as a DNS filter. If site names fail, check that program first.",
                    "یک برنامهٔ محلی مانند فیلتر DNS باید پاسخ دهد. اگر نام سایت‌ها پیدا نمی‌شود، اول همان برنامه را بررسی کنید.",
                ),
                text(loopback),
            );
        }
    }
    let by_hand = ["ipv4", "ipv6"].iter().any(|half| {
        let source = &a["dns_settings"][*half]["source"];
        source.is_string() && source != "automatic"
    });
    if by_hand {
        add(
            "health-dns-manual",
            Level::Note,
            Sure::Certain,
            t("DNS was set by hand", "DNS دستی تنظیم شده است"),
            format!(
                "IPv4: {}. IPv6: {}.",
                dns_source(a, "ipv4", t),
                dns_source(a, "ipv6", t)
            ),
            t(
                "Windows uses these servers instead of those of the network. If site names fail on another network, return to automatic.",
                "ویندوز به‌جای سرورهای شبکه از این سرورها استفاده می‌کند. اگر در شبکهٔ دیگری نام سایت‌ها پیدا نشد، به حالت خودکار برگردید.",
            ),
            String::new(),
        );
    }
}

fn link_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    let a = r.adapter;
    let mut add = |id, area, level, sure, title, seen, means, step: (_, _)| {
        found.push(Finding {
            id,
            area,
            level,
            sure,
            title,
            seen,
            means,
            technical: String::new(),
            action: step.0,
            label: step.1,
        });
    };
    if let Some(bytes) = facts::mtu(a).filter(|n| *n < 1280) {
        add(
            "health-mtu",
            "mtu",
            Level::Check,
            Sure::Certain,
            t("Very small packet size", "اندازهٔ بستهٔ بسیار کوچک"),
            t(
                &format!("The MTU is {bytes} bytes. Most networks use 1500."),
                &format!("مقدار MTU برابر {bytes} بایت است. بیشتر شبکه‌ها از 1500 استفاده می‌کنند."),
            ),
            t(
                "IPv6 needs at least 1280, and small packets slow transfers down. A VPN or a manual change is the usual cause.",
                "IPv6 دست‌کم به 1280 نیاز دارد و بستهٔ کوچک انتقال را کند می‌کند. علت معمول، VPN یا تغییر دستی است.",
            ),
            ("net:1", t("Show details", "نمایش جزئیات")),
        );
    }
    let again = || ("net:reload", t("Check again", "بررسی دوباره"));
    match (a["rx_speed"].as_u64(), a["tx_speed"].as_u64()) {
        (Some(_), None) | (None, Some(_)) => add(
            "health-speed-half",
            "link",
            Level::Note,
            Sure::Possible,
            t(
                "Link speed known in one direction only",
                "سرعت لینک فقط در یک جهت مشخص است",
            ),
            t(
                "The driver reports receiving or sending speed, but not both.",
                "درایور فقط سرعت دریافت یا ارسال را گزارش می‌کند، نه هر دو را.",
            ),
            t(
                "This is a gap in the report and does not prove a fault. Read it again after reconnecting.",
                "این فقط کمبود در گزارش است و خرابی را ثابت نمی‌کند. پس از اتصال دوباره آن را بخوانید.",
            ),
            again(),
        ),
        (Some(rx), Some(tx))
            if rx.max(tx) <= 100_000_000 && a["kind"] == "Ethernet" && a["class"] == "physical" =>
        {
            let speed = format_number(&json!(rx.max(tx)), "rate");
            add(
                "health-speed-low",
                "link",
                Level::Note,
                Sure::Possible,
                t("Slow cable link", "لینک کابلی کند"),
                t(
                    &format!("Both ends agreed on {speed}."),
                    &format!("دو سر کابل روی \u{2066}{speed}\u{2069} توافق کرده‌اند."),
                ),
                t(
                    "Most adapters reach 1 Gbps. An old or damaged cable, a power saving mode or an older switch can be the cause.",
                    "بیشتر آداپتورها به 1 گیگابیت بر ثانیه می‌رسند. کابل قدیمی یا آسیب‌دیده، حالت کم‌مصرف یا سوییچ قدیمی می‌تواند علت باشد.",
                ),
                again(),
            )
        }
        _ => {}
    }
    let shares = |fault: &str| {
        let bad = |side: &str| a[format!("{side}_{fault}")].as_u64().unwrap_or(0);
        let part = |side: &str| facts::share(a, side, fault).unwrap_or(0.);
        (bad("rx").max(bad("tx")), part("rx"), part("tx"))
    };
    let seen = |rx: f64, tx: f64| {
        let (rx, tx) = (percent(rx, t), percent(tx, t));
        t(
            &format!("Since the counters started: {rx} of received and {tx} of sent packets."),
            &format!("از شروع شمارش: {rx} از بسته‌های دریافتی و {tx} از بسته‌های ارسالی."),
        )
    };
    let remember = || {
        (
            "net:remember",
            t("Remember this state", "به‌خاطر سپردن وضعیت"),
        )
    };
    let (count, rx, tx) = shares("errors");
    if count >= 10 && rx.max(tx) >= 0.1 {
        add(
            "health-errors",
            "errors",
            Level::Check,
            Sure::Likely,
            t("Many packets with errors", "بسته‌های دارای خطا زیاد است"),
            seen(rx, tx),
            t(
                "A damaged cable, a weak signal or the driver can cause this. Remember this state and compare later to see whether it grows.",
                "کابل آسیب‌دیده، سیگنال ضعیف یا درایور می‌تواند علت باشد. این وضعیت را به خاطر بسپارید و بعداً مقایسه کنید تا ببینید بیشتر می‌شود یا نه.",
            ),
            remember(),
        );
    }
    let (count, rx, tx) = shares("drops");
    if count >= 100 && rx.max(tx) >= 1. {
        add(
            "health-drops",
            "errors",
            Level::Note,
            Sure::Possible,
            t("Many discarded packets", "بسته‌های کنار گذاشته‌شده زیاد است"),
            seen(rx, tx),
            t(
                "They were dropped without an error, which busy and virtual adapters do. Compare later to see whether it grows.",
                "بدون خطا کنار گذاشته شده‌اند که در آداپتورهای پرکار و مجازی رخ می‌دهد. بعداً مقایسه کنید تا ببینید بیشتر می‌شود یا نه.",
            ),
            remember(),
        );
    }
}

fn route_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    let a = r.adapter;
    for (id, name, family) in [("health-tie-4", "IPv4", 4), ("health-tie-6", "IPv6", 6)] {
        let tied = facts::tied(r.all, family);
        if !tied.iter().any(|(other, _)| other["id"] == a["id"]) {
            continue;
        }
        let rows = tied
            .iter()
            .map(|(a, metric)| format!("{metric}  {}", a["name"].as_str().unwrap_or("—")));
        found.push(Finding {
            id,
            area: "route",
            level: Level::Check,
            sure: Sure::Certain,
            title: t(
                &format!("Two {name} connections with the same priority"),
                &format!("دو اتصال {name} با اولویت یکسان"),
            ),
            seen: t(
                &format!(
                    "{} active default routes share the lowest metric.",
                    tied.len()
                ),
                &format!(
                    "{} مسیر پیش‌فرض فعال، کمترین متریک یکسان را دارند.",
                    tied.len()
                ),
            ),
            means: t(
                "Windows can use either one for the internet, and the choice can change. The lowest metric comes first.",
                "ویندوز می‌تواند هر کدام را برای اینترنت به کار ببرد و این انتخاب ممکن است عوض شود. کمترین متریک در اولویت است.",
            ),
            technical: rows.collect::<Vec<_>>().join("\n"),
            action: "net:1",
            label: t("Show metrics", "نمایش متریک‌ها"),
        });
    }
    let own = matches!(a["class"].as_str(), Some("ppp" | "tunnel"));
    let others: Vec<_> = r
        .all
        .iter()
        .filter(|o| o["id"] != a["id"] && o["up"] == true && facts::is_layered(o))
        .filter_map(|o| o["name"].as_str())
        .collect();
    if own {
        found.push(Finding {
            id: "health-layered",
            area: "",
            level: Level::Note,
            sure: Sure::Certain,
            title: t(
                "This is a VPN, tunnel or dial-up connection",
                "این یک اتصال VPN، تونل یا شماره‌گیری است",
            ),
            seen: t(
                "The interface type that Windows reports says so.",
                "نوع رابطی که ویندوز گزارش می‌کند این را نشان می‌دهد.",
            ),
            means: t(
                "It normally runs on top of another connection and stops when that one stops.",
                "معمولاً روی اتصال دیگری کار می‌کند و با قطع آن، این هم قطع می‌شود.",
            ),
            technical: String::new(),
            action: "net:1",
            label: t("Show details", "نمایش جزئیات"),
        });
    } else if !others.is_empty() {
        found.push(Finding {
            id: "health-other-layered",
            area: "",
            level: Level::Note,
            sure: Sure::Possible,
            title: t(
                "A VPN or virtual adapter is also active",
                "یک VPN یا آداپتور مجازی هم فعال است",
            ),
            seen: if others.len() == 1 {
                t(
                    "One other active adapter is virtual, a tunnel or a VPN.",
                    "یک آداپتور فعال دیگر، مجازی، تونل یا VPN است.",
                )
            } else {
                t(
                    &format!("{} other active adapters are virtual, a tunnel or a VPN.", others.len()),
                    &format!("{} آداپتور فعال دیگر، مجازی، تونل یا VPN هستند.", others.len()),
                )
            },
            means: t(
                "Some traffic may take that way. This reading cannot tell which programs do.",
                "ممکن است بخشی از ترافیک از آن راه بگذرد. از این اطلاعات معلوم نمی‌شود کدام برنامه‌ها.",
            ),
            technical: others.join("\n"),
            action: "net:1",
            label: t("Show adapters", "نمایش آداپتورها"),
        });
    }
}

/// What Windows says about the internet. Only for the connection the answer belongs to.
fn internet_findings(r: &Reading, t: Text, found: &mut Vec<Finding>) {
    if !is_preferred(r) {
        return;
    }
    let p = r.profile;
    let mut add = |id, level, sure, title, seen, means, action, label| {
        found.push(Finding {
            id,
            area: "internet",
            level,
            sure,
            title,
            seen,
            means,
            technical: String::new(),
            action,
            label,
        });
    };
    let traffic = || t("Show traffic", "نمایش ترافیک");
    match p["level"].as_str() {
        Some("constrained") => add(
            "health-portal",
            Level::Check,
            Sure::Likely,
            t(
                "This network may ask you to sign in",
                "ممکن است این شبکه ورود بخواهد",
            ),
            t(
                "Windows reports limited internet access.",
                "ویندوز دسترسی محدود به اینترنت گزارش می‌کند.",
            ),
            t(
                "Hotels, trains and cafés often show a sign-in page first. Open it from the network page of Windows.",
                "هتل، قطار و کافه معمولاً اول یک صفحهٔ ورود نشان می‌دهند. آن را از صفحهٔ شبکه در ویندوز باز کنید.",
            ),
            "open:network-status",
            t("Open in Windows", "باز کردن در ویندوز"),
        ),
        Some("local" | "none") => add(
            "health-no-internet",
            Level::Check,
            Sure::Likely,
            t(
                "Windows reports no internet access",
                "ویندوز دسترسی به اینترنت گزارش نمی‌کند",
            ),
            t(
                "The adapter is connected, but Windows confirms no way to the internet.",
                "آداپتور وصل است، ولی ویندوز راهی به اینترنت را تأیید نمی‌کند.",
            ),
            t(
                "The router, the provider or a firewall can be the cause. The tests show which step fails.",
                "روتر، ارائه‌دهندهٔ اینترنت یا دیوار آتش می‌تواند علت باشد. آزمون‌ها نشان می‌دهند کدام مرحله ناموفق است.",
            ),
            "net:3",
            t("View tests", "نمایش آزمون‌ها"),
        ),
        _ => {}
    }
    if p["over_limit"] == true || p["near_limit"] == true {
        let over = p["over_limit"] == true;
        add(
            "health-limit",
            Level::Check,
            Sure::Certain,
            if over {
                t("Data limit passed", "از سقف مصرف گذشته‌اید")
            } else {
                t("Close to the data limit", "نزدیک سقف مصرف هستید")
            },
            t(
                "Windows compares your usage with the plan of this connection.",
                "ویندوز مصرف شما را با طرح این اتصال مقایسه می‌کند.",
            ),
            t(
                "The provider may charge more or slow the connection down.",
                "ممکن است ارائه‌دهنده هزینهٔ بیشتری بگیرد یا سرعت را کم کند.",
            ),
            "net:2",
            traffic(),
        );
    }
    if p["roaming"] == true {
        add(
            "health-roaming",
            Level::Check,
            Sure::Certain,
            t("Roaming", "رومینگ"),
            t(
                "The connection uses the network of another provider.",
                "این اتصال از شبکهٔ ارائه‌دهندهٔ دیگری استفاده می‌کند.",
            ),
            t(
                "Data can cost extra until you are back in your own network.",
                "تا بازگشت به شبکهٔ خودتان ممکن است مصرف داده هزینهٔ بیشتری داشته باشد.",
            ),
            "net:2",
            traffic(),
        );
    }
    if matches!(p["cost"].as_str(), Some("fixed" | "variable")) {
        add(
            "health-metered",
            Level::Note,
            Sure::Certain,
            t("Metered connection", "اتصال محدود (metered)"),
            t(
                "Windows counts the data of this connection against an allowance or a price.",
                "ویندوز مصرف این اتصال را با سهمیه یا هزینه حساب می‌کند.",
            ),
            t(
                "Windows and some apps postpone updates and background transfers here.",
                "ویندوز و بعضی برنامه‌ها به‌روزرسانی و انتقال پس‌زمینه را در این اتصال عقب می‌اندازند.",
            ),
            "net:2",
            traffic(),
        );
    }
}

/// "2 things to check" and the color role that goes with it.
pub(super) fn summary(found: &[Finding], t: Text) -> (String, &'static str) {
    let count = found.iter().filter(|f| f.level != Level::Note).count();
    let title = match count {
        0 => t("No problems found", "مشکلی پیدا نشد"),
        1 => t("1 thing to check", "1 مورد برای بررسی"),
        n => t(
            &format!("{n} things to check"),
            &format!("{n} مورد برای بررسی"),
        ),
    };
    let tone = match found.first().map(|f| f.level) {
        Some(Level::Problem) => "error",
        Some(Level::Check) => "warning",
        _ => "ok",
    };
    (title, tone)
}

/// Checks that ran without a result, and those that Windows gave no data for.
fn coverage(r: &Reading, found: &[Finding], t: Text) -> (String, String) {
    let connected = State::of(r.adapter) == State::Connected;
    let (mut fine, mut missing) = (Vec::new(), Vec::new());
    for (area, en, fa) in AREAS {
        if !connected && area != "link" {
            continue;
        }
        if !is_known(r, area) {
            // Another adapter being preferred is no gap in this reading.
            if area != "internet" || is_preferred(r) || r.profile.is_null() {
                missing.push(t(en, fa));
            }
        } else if !found
            .iter()
            .any(|f| f.area == area && f.level != Level::Note)
        {
            fine.push(t(en, fa));
        }
    }
    let comma = t(", ", "، ");
    (fine.join(&comma), missing.join(&comma))
}

fn finding_row(f: &Finding, t: Text) -> Value {
    let (level, tone) = match f.level {
        Level::Problem => (t("Problem", "مشکل"), "error"),
        Level::Check => (t("Worth checking", "نیازمند بررسی"), "warning"),
        Level::Note => (t("For information", "برای اطلاع"), "muted"),
    };
    let sure = match f.sure {
        Sure::Certain => t("reported by Windows", "گزارش مستقیم ویندوز"),
        Sure::Likely => t("likely, not certain", "محتمل، نه قطعی"),
        Sure::Possible => t("only a possibility", "فقط یک احتمال"),
    };
    let external = f.action.starts_with("open:");
    let mut item = row(
        f.id,
        &f.title,
        &f.means,
        vec![json!({"a":f.action,"label":f.label,"external":external})],
    );
    item["seen"] = json!(f.seen);
    item["technical"] = json!(f.technical);
    item["tone"] = json!(tone);
    item["sure"] = json!(format!("{level} · {sure}"));
    item
}

impl App {
    pub(super) fn net_reading<'a>(&'a self, adapter: &'a Value) -> Reading<'a> {
        Reading {
            adapter,
            all: &self.net.adapters,
            profile: &self.net.profile,
            age: self.net.age(),
        }
    }
    pub(super) fn net_health(&self, a: &Value) -> Vec<Value> {
        let t: Text = &|a, b| self.t(a, b);
        let reading = self.net_reading(a);
        let found = findings(&reading, t);
        let (title, tone) = summary(&found, t);
        let (fine, missing) = coverage(&reading, &found, t);
        let mut lines = vec![t(
            &format!(
                "Read on this computer at {}. No network requests.",
                self.net.clock
            ),
            &format!(
                "در ساعت {} از همین رایانه خوانده شد. بدون درخواست شبکه.",
                self.net.clock
            ),
        )];
        if !fine.is_empty() {
            lines.push(format!(
                "{} {fine}.",
                t("Checked without a problem:", "بررسی‌شده و بدون مشکل:")
            ));
        }
        if !missing.is_empty() {
            lines.push(format!(
                "{} {missing}.",
                t("Not reported by Windows:", "ویندوز گزارش نکرده است:")
            ));
        }
        let rows: Vec<_> = found.iter().map(|f| finding_row(f, t)).collect();
        vec![
            json!({"special":"findings","title":title,"sub":lines.join("\n"),"tone":tone,"rows":rows}),
            group(
                "",
                vec![row(
                    "health-online",
                    t("Is the internet reachable?", "آیا اینترنت در دسترس است؟"),
                    format!(
                        "{}\n{}",
                        self.net_level(),
                        t(
                            "This page verifies nothing beyond this computer. The optional tests do, and they can take the route of another adapter.",
                            "این صفحه چیزی بیرون از این رایانه را تأیید نمی‌کند. آزمون‌های اختیاری این کار را می‌کنند و ممکن است از مسیر آداپتور دیگری بگذرند.",
                        )
                    ),
                    vec![btn("net:3", t("View tests", "نمایش آزمون‌ها"))],
                )],
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(a: &str, _: &str) -> String {
        a.to_owned()
    }
    fn fa(_: &str, b: &str) -> String {
        b.to_owned()
    }
    fn address(text: &str, origin: &str, state: &str) -> Value {
        let family = if text.contains(':') { 6 } else { 4 };
        json!({"address":text,"family":family,"origin":origin,"state":state,"valid":3600,"preferred":1800})
    }
    /// A healthy adapter with both IP versions.
    fn healthy() -> Value {
        let mut a = json!({
            "id":"one","name":"Ethernet","kind":"Ethernet","class":"physical","up":true,"admin":"up",
            "media":"connected","oper":"up","ipv6_enabled":true,"mtu":1500,"mtu4":1500,"mtu6":1500,
            "addresses":[
                address("192.0.2.10/24", "dhcp", "preferred"),
                address("2001:db8::10/64", "router", "preferred"),
                address("fe80::10/64", "link_local", "preferred")
            ],
            "ipv4":["192.0.2.10/24"],"ipv6":["2001:db8::10/64","fe80::10/64"],
            "prefixes":["192.0.2.0/24","2001:db8::/64"],"gateway":["192.0.2.1","fe80::1"],
            "routes":[{"family":4,"gateway":"192.0.2.1","metric":25},{"family":6,"gateway":"fe80::1","metric":281}],
            "dns":["192.0.2.53","2001:db8::53"],
            "rx_speed":1_000_000_000,"tx_speed":1_000_000_000,"rx_packets":1_000_000,"tx_packets":1_000_000
        });
        a["dns_settings"] = json!({"ipv4":{"source":"automatic"},"ipv6":{"source":"automatic"}});
        for key in ["rx_errors", "tx_errors", "rx_drops", "tx_drops"] {
            a[key] = json!(0);
        }
        a
    }
    fn check(adapter: &Value) -> Vec<Finding> {
        check_with(adapter, &Value::Null, 0)
    }
    fn check_with(adapter: &Value, profile: &Value, age: u64) -> Vec<Finding> {
        let all = [adapter.clone()];
        findings(
            &Reading {
                adapter,
                all: &all,
                profile,
                age,
            },
            &en,
        )
    }
    fn ids(found: &[Finding]) -> Vec<&str> {
        found.iter().map(|f| f.id).collect()
    }
    fn level(found: &[Finding], id: &str) -> Option<Level> {
        found.iter().find(|f| f.id == id).map(|f| f.level)
    }

    #[test]
    fn a_healthy_adapter_has_nothing_to_check() {
        let a = healthy();
        let found = check(&a);
        assert!(found.is_empty(), "{:?}", ids(&found));
        let (title, tone) = summary(&found, &en);
        assert_eq!((title.as_str(), tone), ("No problems found", "ok"));
    }

    /// The old check called this fine, because one of the two addresses reached beyond the link.
    #[test]
    fn private_ipv4_address_is_reported_while_ipv6_works() {
        let mut a = healthy();
        a["addresses"][0] = address("169.254.2.1/16", "link_local", "preferred");
        a["ipv4"] = json!(["169.254.2.1/16"]);
        a["gateway"] = json!(["fe80::1"]);
        a["routes"] = json!([{"family":6,"gateway":"fe80::1","metric":281}]);
        let found = check(&a);
        assert_eq!(ids(&found), ["health-self-assigned"]);
        assert_eq!(found[0].level, Level::Check);
        assert!(found[0].seen.contains("169.254") && found[0].means.contains("IPv6 has a usable"));
        assert!(found[0].means.contains("No DHCP server answered"));
        // With DHCP off nobody was asked, so no server is blamed.
        a["dhcp"] = json!(false);
        assert!(
            check(&a)[0].means.contains("(DHCP) are off")
                && !check(&a)[0].means.contains("answered")
        );
        a["dhcp"] = json!(true);
        assert_eq!(found[0].technical, "169.254.2.1/16");
        // Without IPv6 the connection cannot work at all.
        a["addresses"].as_array_mut().unwrap().truncate(1);
        assert_eq!(
            level(&check(&a), "health-self-assigned"),
            Some(Level::Problem)
        );
        // Host adapters of virtual machines normally look like this.
        a["class"] = json!("virtual");
        assert_eq!(level(&check(&a), "health-self-assigned"), Some(Level::Note));
        // An address somebody typed in was not picked by Windows.
        a["addresses"][0]["origin"] = json!("manual");
        assert_eq!(level(&check(&a), "health-self-assigned"), None);
    }

    #[test]
    fn link_states_have_their_own_answer_and_stop_further_checks() {
        for (admin, media, oper, kind, id, action) in [
            (
                "down",
                Value::Null,
                "down",
                "Ethernet",
                "health-disabled",
                "open:network-advancedsettings",
            ),
            (
                "up",
                json!("disconnected"),
                "down",
                "Wi-Fi",
                "health-media",
                "open:network-wifi",
            ),
            (
                "up",
                json!("disconnected"),
                "down",
                "Ethernet",
                "health-media",
                "net:reload",
            ),
            (
                "up",
                Value::Null,
                "dormant",
                "Ethernet",
                "health-not-ready",
                "net:reload",
            ),
        ] {
            let a = json!({"id":"one","up":false,"admin":admin,"media":media,"oper":oper,"kind":kind,"addresses":[],"gateway":[],"dns":[]});
            let found = check(&a);
            assert_eq!((ids(&found), found[0].action), (vec![id], action));
            assert_eq!(found[0].level, Level::Problem);
            // With another working connection this is no emergency.
            let all = [a.clone(), healthy()];
            let found = findings(
                &Reading {
                    adapter: &a,
                    all: &all,
                    profile: &Value::Null,
                    age: 0,
                },
                &en,
            );
            assert_eq!(found[0].level, Level::Check);
        }
        // A cable is no advice for Bluetooth or for a helper adapter of Wi-Fi Direct.
        let mut a = json!({"id":"one","up":false,"media":"disconnected","kind":"Ethernet","class":"physical","medium":"bluetooth"});
        assert!(check(&a)[0].means.contains("Bluetooth"));
        a["medium"] = Value::Null;
        assert!(check(&a)[0].means.contains("cable"));
        a["kind"] = json!("Wi-Fi");
        a["class"] = json!("virtual");
        assert_eq!(
            (check(&a)[0].id, check(&a)[0].action),
            ("health-media", "net:reload")
        );
        a["kind"] = json!("Cellular");
        a["class"] = json!("physical");
        assert_eq!(check(&a)[0].action, "open:network-cellular");
        // Nothing is claimed about an adapter Windows says nothing about.
        assert!(check(&json!({"id":"one"})).is_empty());
    }

    #[test]
    fn address_states_are_named() {
        let mut a = healthy();
        a["addresses"][0]["state"] = json!("duplicate");
        let found = check(&a);
        assert_eq!(found[0].id, "health-duplicate");
        assert_eq!(
            (found[0].level, found[0].sure),
            (Level::Problem, Sure::Certain)
        );
        assert!(level(&found, "health-gateway-4").is_none());

        let mut a = healthy();
        a["addresses"][0]["state"] = json!("deprecated");
        a["addresses"][1]["valid"] = json!(0);
        assert_eq!(ids(&check(&a)), ["health-expiring-4", "health-expiring-6"]);
        // One old temporary address next to a current one is normal.
        a["addresses"][0]["state"] = json!("preferred");
        a["addresses"].as_array_mut().unwrap().push(address(
            "2001:db8::99/64",
            "temporary",
            "preferred",
        ));
        assert!(check(&a).is_empty());

        a["addresses"] = json!([]);
        assert_eq!(check(&a)[0].id, "health-no-address");
        a["addresses"] = json!([address("fe80::10/64", "link_local", "preferred")]);
        assert_eq!(check(&a)[0].id, "health-link-local");
        a["addresses"] = Value::Null;
        assert!(level(&check(&a), "health-no-address").is_none());
        let mut a = healthy();
        a["addresses"][1]["state"] = json!("tentative");
        assert_eq!(ids(&check(&a)), ["health-tentative"]);
    }

    #[test]
    fn each_ip_version_needs_its_own_gateway() {
        let mut a = healthy();
        a["gateway"] = json!(["192.0.2.1"]);
        a["routes"] = json!([{"family":4,"gateway":"192.0.2.1","metric":25}]);
        assert_eq!(ids(&check(&a)), ["health-gateway-6"]);
        // Unique local addresses never lead to the internet, so nothing is missing.
        a["addresses"][1] = address("fd00:db8::10/64", "router", "preferred");
        assert!(check(&a).is_empty());
        // A direct default route of a point-to-point link needs no gateway address.
        let mut a = healthy();
        a["gateway"] = json!([]);
        a["routes"] = json!([{"family":4,"gateway":"0.0.0.0","metric":5},{"family":6,"gateway":"::","metric":5}]);
        assert!(check(&a).is_empty());
        a["routes"] = json!([]);
        a["class"] = json!("ppp");
        let found = check(&a);
        assert!(found.iter().all(|f| f.level == Level::Note));
        assert!(ids(&found).contains(&"health-layered"));
        let mut a = healthy();
        a["addresses"][0] = address("198.51.100.10/24", "manual", "preferred");
        a["ipv4"] = json!(["198.51.100.10/24"]);
        a["prefixes"] = json!(["198.51.100.0/24", "2001:db8::/64"]);
        assert_eq!(ids(&check(&a)), ["health-gateway-distant"]);
    }

    #[test]
    fn one_ip_version_is_information_and_not_a_fault() {
        let mut a = healthy();
        a["addresses"] = json!([address("192.0.2.10/24", "dhcp", "preferred")]);
        a["ipv6_enabled"] = json!(false);
        let found = check(&a);
        assert_eq!(
            (ids(&found), found[0].level),
            (vec!["health-ipv4-only"], Level::Note)
        );
        assert!(found[0].seen.contains("turned off"));
        assert_eq!(summary(&found, &en), ("No problems found".to_owned(), "ok"));
        a["addresses"] = json!([address("2001:db8::10/64", "router", "preferred")]);
        assert_eq!(ids(&check(&a)), ["health-ipv6-only"]);
    }

    #[test]
    fn dns_entries_that_cannot_answer_are_told_apart() {
        for (servers, expected) in [
            (json!([]), vec!["health-dns-missing"]),
            (
                json!(["fec0:0:0:ffff::1", "fec0:0:0:ffff::2", "fec0:0:0:ffff::3"]),
                vec!["health-dns-missing"],
            ),
            (json!(["127.0.0.1"]), vec!["health-dns-loopback"]),
            (json!(["169.254.7.7"]), vec!["health-dns-private"]),
            (json!(["192.0.2.53", "fec0:0:0:ffff::1"]), vec![]),
            (Value::Null, vec![]),
        ] {
            let mut a = healthy();
            a["dns"] = servers;
            assert_eq!(ids(&check(&a)), expected);
        }
        let mut a = healthy();
        a["dns_settings"]["ipv6"]["source"] = json!("manual");
        let found = check(&a);
        assert_eq!(
            (ids(&found), found[0].level),
            (vec!["health-dns-manual"], Level::Note)
        );
        assert!(
            found[0].seen.contains("IPv4: automatic")
                && found[0].seen.contains("IPv6: set by hand")
        );
        a["dns_settings"] = Value::Null;
        assert!(check(&a).is_empty());
    }

    #[test]
    fn numbers_are_judged_as_shares_and_need_enough_packets() {
        let mut a = healthy();
        a["rx_errors"] = json!(900);
        assert!(check(&a).is_empty(), "0.09 percent is still quiet");
        a["rx_errors"] = json!(5000);
        let found = check(&a);
        assert_eq!(
            (ids(&found), found[0].action),
            (vec!["health-errors"], "net:remember")
        );
        assert!(found[0].seen.contains("0.50% of received and 0% of sent"));
        a["rx_errors"] = json!(0);
        a["tx_drops"] = json!(20_000);
        assert_eq!(ids(&check(&a)), ["health-drops"]);
        a["tx_drops"] = json!(3);
        a["tx_packets"] = json!(10);
        assert!(check(&a).is_empty(), "three packets prove nothing");
        let mut a = healthy();
        a["mtu6"] = json!(1000);
        assert_eq!(ids(&check(&a)), ["health-mtu"]);
        let mut a = healthy();
        a["tx_speed"] = Value::Null;
        assert_eq!(ids(&check(&a)), ["health-speed-half"]);
        a["rx_speed"] = json!(100_000_000);
        a["tx_speed"] = json!(100_000_000);
        assert_eq!(ids(&check(&a)), ["health-speed-low"]);
        a["rx_speed"] = Value::Null;
        a["tx_speed"] = Value::Null;
        assert!(check(&a).is_empty());
    }

    #[test]
    fn other_adapters_only_count_when_they_matter() {
        let a = healthy();
        let mut b = healthy();
        b["id"] = json!("two");
        b["name"] = json!("Wi-Fi");
        b["routes"][1]["metric"] = json!(300);
        let run = |b: &Value| {
            let all = [a.clone(), b.clone()];
            findings(
                &Reading {
                    adapter: &a,
                    all: &all,
                    profile: &Value::Null,
                    age: 0,
                },
                &en,
            )
        };
        let found = run(&b);
        assert_eq!(ids(&found), ["health-tie-4"]);
        assert_eq!(found[0].technical, "25  Ethernet\n25  Wi-Fi");
        b["class"] = json!("virtual");
        b["routes"] = json!([]);
        let found = run(&b);
        assert_eq!(ids(&found), ["health-other-layered"]);
        assert!(found[0].means.contains("Some traffic") && !found[0].means.contains("All traffic"));
        b["up"] = json!(false);
        assert!(run(&b).is_empty());
    }

    #[test]
    fn internet_state_and_cost_belong_to_the_preferred_connection() {
        let a = healthy();
        let p = json!({"id":"one","level":"constrained","cost":"fixed","roaming":true,"near_limit":true});
        assert_eq!(
            ids(&check_with(&a, &p, 0)),
            [
                "health-portal",
                "health-limit",
                "health-roaming",
                "health-metered"
            ]
        );
        let other = json!({"id":"two","level":"none","cost":"fixed","roaming":true});
        assert!(check_with(&a, &other, 0).is_empty());
        let p = json!({"id":"one","level":"local","cost":"unrestricted","roaming":false});
        let found = check_with(&a, &p, 0);
        assert_eq!(
            (ids(&found), found[0].action),
            (vec!["health-no-internet"], "net:3")
        );
        let p = json!({"id":"one","level":"unknown"});
        assert!(check_with(&a, &p, 0).is_empty());
    }

    #[test]
    fn an_old_reading_says_so_and_urgent_findings_come_first() {
        let mut a = healthy();
        assert!(check_with(&a, &Value::Null, STALE).is_empty());
        assert_eq!(ids(&check_with(&a, &Value::Null, 185)), ["health-old"]);
        a["addresses"][0]["state"] = json!("duplicate");
        a["dns_settings"]["ipv4"]["source"] = json!("manual");
        let found = check_with(&a, &Value::Null, 185);
        assert_eq!(
            ids(&found),
            ["health-duplicate", "health-old", "health-dns-manual"]
        );
        assert_eq!(
            summary(&found, &en),
            ("2 things to check".to_owned(), "error")
        );
        assert_eq!(summary(&found, &fa).0, "2 مورد برای بررسی");
    }

    #[test]
    fn unreported_data_is_listed_and_never_counted_as_fine() {
        let mut a = healthy();
        a["rx_packets"] = Value::Null;
        a["dns_settings"] = Value::Null;
        let all = [a.clone()];
        let r = Reading {
            adapter: &a,
            all: &all,
            profile: &Value::Null,
            age: 0,
        };
        let (fine, missing) = coverage(&r, &findings(&r, &en), &en);
        assert_eq!(missing, "DNS, errors, internet state and cost");
        assert_eq!(
            fine,
            "link, addresses, gateway, packet size, route priority"
        );
    }

    #[test]
    fn every_row_answers_the_four_questions_in_both_languages() {
        let mut a = healthy();
        a["addresses"][0] = address("169.254.2.1/16", "link_local", "preferred");
        a["dns"] = json!([]);
        a["mtu4"] = json!(600);
        let all = [a.clone()];
        let profile = json!({"id":"one","level":"local","cost":"variable","over_limit":true});
        let r = Reading {
            adapter: &a,
            all: &all,
            profile: &profile,
            age: 600,
        };
        let (english, persian) = (findings(&r, &en), findings(&r, &fa));
        assert!(english.len() >= 6);
        for (e, p) in english.iter().zip(&persian) {
            let (e, p) = (finding_row(e, &en), finding_row(p, &fa));
            for key in ["title", "seen", "sub", "sure"] {
                let (e, p) = (e[key].as_str().unwrap(), p[key].as_str().unwrap());
                assert!(
                    !e.is_empty() && e.is_ascii() || e.contains(['·', 'é']),
                    "{e}"
                );
                assert!(p.chars().any(|c| ('آ'..='ی').contains(&c)), "{p}");
            }
            assert_eq!(e["buttons"].as_array().unwrap().len(), 1);
            assert_eq!(e["buttons"][0]["a"], p["buttons"][0]["a"]);
        }
    }
}
