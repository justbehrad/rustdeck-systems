//! Independent numeric locale overrides. Keep pattern-dependent values such
//! as short date, time and currency symbol placement in Windows Settings.
use super::{Spec, choice, number, switch};

pub(super) const SETTINGS: &[Spec] = &[
    choice(
        "region.firstDay",
        &[
            ("Monday", "دوشنبه"),
            ("Tuesday", "سه‌شنبه"),
            ("Wednesday", "چهارشنبه"),
            ("Thursday", "پنجشنبه"),
            ("Friday", "جمعه"),
            ("Saturday", "شنبه"),
            ("Sunday", "یکشنبه"),
        ],
    )
    .scoped(),
    choice(
        "region.firstWeek",
        &[
            ("Week with New Year’s Day", "هفتهٔ شامل اولین روز سال"),
            ("First full week", "اولین هفتهٔ کامل"),
            (
                "First week with four or more days",
                "اولین هفته با دست‌کم چهار روز از سال",
            ),
        ],
    )
    .scoped(),
    choice(
        "region.measurement",
        &[("Metric", "متریک"), ("US customary", "رایج در آمریکا")],
    )
    .scoped(),
    choice(
        "region.paper",
        &[
            ("US Letter", "لتر آمریکا"),
            ("US Legal", "لیگال آمریکا"),
            ("A3", "A3"),
            ("A4", "A4"),
        ],
    )
    .scoped(),
    number("region.numberDigits", 0, 9).scoped(),
    number("region.currencyDigits", 0, 9).scoped(),
    switch("region.leadingZero").scoped(),
    choice(
        "region.negativeFormat",
        &[
            ("Parentheses", "در پرانتز"),
            ("Sign before number", "علامت پیش از عدد"),
            ("Sign and space before number", "علامت و فاصله پیش از عدد"),
            ("Sign after number", "علامت پس از عدد"),
            ("Space and sign after number", "فاصله و علامت پس از عدد"),
        ],
    )
    .scoped(),
    choice(
        "region.digitShape",
        &[
            ("Use context", "بر اساس متن"),
            ("Latin digits", "ارقام لاتین"),
            ("Native digits", "ارقام بومی"),
        ],
    )
    .scoped(),
];
