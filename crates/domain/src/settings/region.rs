//! Overrides of the current user's regional format. The short date pattern
//! stays in Windows Settings because reordering it cannot be undone exactly.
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
        "region.calendar",
        &[
            ("Gregorian", "میلادی"),
            ("Gregorian (US English)", "میلادی (انگلیسی آمریکا)"),
            ("Japanese era", "تقویم دوره‌ای ژاپنی"),
            ("Taiwan", "تقویم تایوانی"),
            ("Korean Tangun era", "تقویم کره‌ای (تانگون)"),
            ("Hijri (lunar)", "هجری قمری"),
            ("Thai Buddhist", "بودایی تایلندی"),
            ("Hebrew (lunar)", "عبری"),
            (
                "Gregorian (Middle East French)",
                "میلادی (فرانسوی خاورمیانه)",
            ),
            ("Gregorian (Arabic)", "میلادی (عربی)"),
            (
                "Gregorian (transliterated English)",
                "میلادی (آوانویسی انگلیسی)",
            ),
            (
                "Gregorian (transliterated French)",
                "میلادی (آوانویسی فرانسوی)",
            ),
            ("Persian (solar Hijri)", "هجری شمسی"),
            ("Um al-Qura", "ام‌القری"),
        ],
    )
    .scoped(),
    switch("region.clock24").scoped(),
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
    choice(
        "region.decimalSymbol",
        &[
            ("Point (.)", "نقطه (.)"),
            ("Comma (,)", "ویرگول انگلیسی (,)"),
            (
                "Arabic decimal separator (٫)",
                "نماد اعشار فارسی و عربی (٫)",
            ),
            (
                "Arabic thousands separator (٬)",
                "جداکنندهٔ هزارگان فارسی و عربی (٬)",
            ),
            ("Space", "فاصله"),
            ("No-break space", "فاصلهٔ نشکن"),
            ("Narrow no-break space", "فاصلهٔ نشکن باریک"),
            ("Apostrophe (')", "آپاستروف (')"),
            ("Right single quotation mark (’)", "آپاستروف خمیده (’)"),
            ("Slash (/)", "خط مورب (/)"),
        ],
    )
    .scoped(),
    choice(
        "region.groupSymbol",
        &[
            ("Point (.)", "نقطه (.)"),
            ("Comma (,)", "ویرگول انگلیسی (,)"),
            (
                "Arabic decimal separator (٫)",
                "نماد اعشار فارسی و عربی (٫)",
            ),
            (
                "Arabic thousands separator (٬)",
                "جداکنندهٔ هزارگان فارسی و عربی (٬)",
            ),
            ("Space", "فاصله"),
            ("No-break space", "فاصلهٔ نشکن"),
            ("Narrow no-break space", "فاصلهٔ نشکن باریک"),
            ("Apostrophe (')", "آپاستروف (')"),
            ("Right single quotation mark (’)", "آپاستروف خمیده (’)"),
            ("Slash (/)", "خط مورب (/)"),
        ],
    )
    .scoped(),
    choice(
        "region.numberGrouping",
        &[
            ("123,456,789", "۱۲۳٬۴۵۶٬۷۸۹"),
            ("12,34,56,789", "۱۲٬۳۴٬۵۶٬۷۸۹"),
            ("123456789", "۱۲۳۴۵۶۷۸۹ (بدون گروه‌بندی)"),
            ("123456,789", "۱۲۳۴۵۶٬۷۸۹"),
        ],
    )
    .scoped(),
    choice(
        "region.listSeparator",
        &[
            ("Comma (,)", "ویرگول انگلیسی (,)"),
            ("Semicolon (;)", "نقطه‌ویرگول انگلیسی (;)"),
            ("Arabic comma (،)", "ویرگول فارسی و عربی (،)"),
            ("Arabic semicolon (؛)", "نقطه‌ویرگول فارسی و عربی (؛)"),
        ],
    )
    .scoped(),
    number("region.numberDigits", 0, 9).scoped(),
    choice(
        "region.currencyFormat",
        &[
            ("¤1.1", "\u{200E}¤۱.۱\u{200E}"),
            ("1.1¤", "\u{200E}۱.۱¤\u{200E}"),
            ("¤ 1.1", "\u{200E}¤ ۱.۱\u{200E}"),
            ("1.1 ¤", "\u{200E}۱.۱ ¤\u{200E}"),
        ],
    )
    .scoped(),
    choice(
        "region.negativeCurrency",
        &[
            ("(¤1.1)", "\u{200E}(¤۱.۱)\u{200E}"),
            ("-¤1.1", "\u{200E}-¤۱.۱\u{200E}"),
            ("¤-1.1", "\u{200E}¤-۱.۱\u{200E}"),
            ("¤1.1-", "\u{200E}¤۱.۱-\u{200E}"),
            ("(1.1¤)", "\u{200E}(۱.۱¤)\u{200E}"),
            ("-1.1¤", "\u{200E}-۱.۱¤\u{200E}"),
            ("1.1-¤", "\u{200E}۱.۱-¤\u{200E}"),
            ("1.1¤-", "\u{200E}۱.۱¤-\u{200E}"),
            ("-1.1 ¤", "\u{200E}-۱.۱ ¤\u{200E}"),
            ("-¤ 1.1", "\u{200E}-¤ ۱.۱\u{200E}"),
            ("1.1 ¤-", "\u{200E}۱.۱ ¤-\u{200E}"),
            ("¤ 1.1-", "\u{200E}¤ ۱.۱-\u{200E}"),
            ("¤ -1.1", "\u{200E}¤ -۱.۱\u{200E}"),
            ("1.1- ¤", "\u{200E}۱.۱- ¤\u{200E}"),
            ("(¤ 1.1)", "\u{200E}(¤ ۱.۱)\u{200E}"),
            ("(1.1 ¤)", "\u{200E}(۱.۱ ¤)\u{200E}"),
        ],
    )
    .scoped(),
    choice(
        "region.currencyDecimalSymbol",
        &[
            ("Point (.)", "نقطه (.)"),
            ("Comma (,)", "ویرگول انگلیسی (,)"),
            (
                "Arabic decimal separator (٫)",
                "نماد اعشار فارسی و عربی (٫)",
            ),
            (
                "Arabic thousands separator (٬)",
                "جداکنندهٔ هزارگان فارسی و عربی (٬)",
            ),
            ("Space", "فاصله"),
            ("No-break space", "فاصلهٔ نشکن"),
            ("Narrow no-break space", "فاصلهٔ نشکن باریک"),
            ("Apostrophe (')", "آپاستروف (')"),
            ("Right single quotation mark (’)", "آپاستروف خمیده (’)"),
            ("Slash (/)", "خط مورب (/)"),
        ],
    )
    .scoped(),
    choice(
        "region.currencyGroupSymbol",
        &[
            ("Point (.)", "نقطه (.)"),
            ("Comma (,)", "ویرگول انگلیسی (,)"),
            (
                "Arabic decimal separator (٫)",
                "نماد اعشار فارسی و عربی (٫)",
            ),
            (
                "Arabic thousands separator (٬)",
                "جداکنندهٔ هزارگان فارسی و عربی (٬)",
            ),
            ("Space", "فاصله"),
            ("No-break space", "فاصلهٔ نشکن"),
            ("Narrow no-break space", "فاصلهٔ نشکن باریک"),
            ("Apostrophe (')", "آپاستروف (')"),
            ("Right single quotation mark (’)", "آپاستروف خمیده (’)"),
            ("Slash (/)", "خط مورب (/)"),
        ],
    )
    .scoped(),
    choice(
        "region.currencyGrouping",
        &[
            ("123,456,789", "۱۲۳٬۴۵۶٬۷۸۹"),
            ("12,34,56,789", "۱۲٬۳۴٬۵۶٬۷۸۹"),
            ("123456789", "۱۲۳۴۵۶۷۸۹ (بدون گروه‌بندی)"),
            ("123456,789", "۱۲۳۴۵۶٬۷۸۹"),
        ],
    )
    .scoped(),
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
        "region.negativeSign",
        &[
            ("Hyphen-minus (-)", "خط تیره (-)"),
            ("Minus sign (−)", "علامت منها (−)"),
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
