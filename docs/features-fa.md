# فهرست کامل قابلیت‌های RustDeck Systems نسخهٔ ۰٫۲٫۰

برای جست‌وجو در برنامه Ctrl+K را بزنید و نام فارسی یا انگلیسی را بنویسید. بخش «همهٔ کنترل‌ها» در خانه، ۹۰ تنظیم قابل ویرایش را یکجا نشان می‌دهد. برنامه مقدار فعلی را می‌خواند و پیش‌نویس را برای مرور نشان می‌دهد. «اعمال» تنظیم ویندوز را تغییر می‌دهد. اگر مقدار یا دستگاه عوض شده باشد ممکن است بازگردانی ممکن نباشد.

## امکانات برنامه

- **خانه و جست‌وجو** — سنجاق کردن و جابه‌جایی میانبرها، دسترسی به آخرین اجرا، جست‌وجوی فارسی و انگلیسی و فیلتر کنترل‌ها بر اساس گروه.
- **کارایی** — پردازنده، حافظهٔ کل، مصرف‌شده و در دسترس، زمان کارکرد، میانگین و اوج مصرف پردازنده و توقف پایش. حداکثر ۶۰ نمونه در حافظه می‌ماند و با خروج از صفحه پاک می‌شود.
- **پروفایل‌ها** — ساخت، ذخیره، ویرایش، حذف، ورود و خروج فایل، الگوها، مقایسهٔ دو پروفایل، جابه‌جایی طرفین و نمایش تفاوت‌ها. مقایسه تنظیمی را تغییر نمی‌دهد.
- **تاریخچه** — مرور نتیجهٔ هر تغییر و پیشنهاد بازگردانی مواردی که هنوز با نتیجهٔ ثبت‌شده سازگارند.
- **خودکارسازی** — هنگام اتصال یا قطع برق، در زمان باز بودن برنامه، یک پروفایل برای مرور پیشنهاد می‌شود. اجرای تغییر به تأیید شما نیاز دارد.
- **ظاهر** — فارسی راست‌به‌چپ و انگلیسی، تم روشن و تیره، هماهنگی با میزبان و گزینه‌های Solid، Mica، Acrylic و Liquid Glass. شیشهٔ مایع به پشتیبانی سخت‌افزار وابسته است و ممکن است پنجره در ضبط صفحه دیده نشود.
- **دربارهٔ برنامه** — نسخه، مجوزها، راهنمای مشارکت و نام‌های Behrad Ghasemi، ParsaESC و Danyal.
- **خط فرمان** — در بستهٔ قابل‌حمل دستور `rustdeck.com --help` را اجرا کنید. فهرست کنترل‌ها، خواندن مقدارها، جست‌وجو، پروفایل، تاریخچه، پیش‌نمایش، بازگردانی و خروجی JSON در دسترس هستند.

## هشت زبانهٔ شبکه و اینترنت

| بخش | کاربرد |
|---|---|
| نمای کلی | وضعیت اتصال، نوع شبکه، سیگنال و اطلاعات هزینه و رومینگ در صورت پشتیبانی ویندوز |
| آداپتورها | انتخاب رابط، نشانی‌ها، دروازه، DNS، DHCP، MAC، MTU، سرعت لینک و شمارنده‌ها |
| ترافیک | نرخ دریافت و ارسال، تغییر واحد و بازه، توقف و ادامه، بازنشانی، هشدار مصرف در دورهٔ پایش و کپی CSV |
| آزمون‌ها | با اقدام شما، حل نام و درخواست HTTPS به مایکروسافت و دریافت نمونهٔ ۵ مگابایتی از Cloudflare. سرویس مقصد نشانی عمومی را می‌بیند |
| تنظیمات | دسترسی به تنظیمات ویندوز و مسیر تغییر DNS و DNS رمزگذاری‌شده |
| عیب‌یابی | بررسی محلی اتصال، نشانی‌ها، دروازه و وضعیت پیکربندی DNS |
| ماشین حساب | تخمین زمان انتقال از روی حجم و سرعت |
| زیرشبکه | محاسبهٔ آفلاین CIDR برای IPv4 و IPv6، محدوده، اندازه و کپی نتیجه |

## فهرست جست‌وجو

جمعاً ۲۹۹ مورد در فهرست وجود دارد. نسخهٔ منتشرشدهٔ ۰٫۲٫۰ شامل ۵۲ کنترل مستقیم است و ۳۸ کنترل دیگر در کد فعلی قرار دارند و با انتشار بعدی عرضه می‌شوند. هر ردیف زیر یک مدخل جست‌وجو است. صفحات داخلی مانند مقایسه و ابزارهای شبکه جداگانه در بخش بالا توضیح داده شده‌اند. نسخه، سیاست‌های ویندوز و سخت‌افزار می‌توانند دسترسی را محدود کنند. [گزارش آزمون‌ها](qa.md) و [جدول شرایط و مسیرها](coverage.md) جزئیات بیشتری دارند.

## ۹۰ کنترل مستقیم

| گروه | نام فارسی | نام انگلیسی | شناسه |
|---|---|---|---|
| دسترس‌پذیری | جلوه‌های حرکتی در برنامه‌ها | Animation effects in apps | `accessibility.animations` |
| دسترس‌پذیری | درخواست زیرنویس صدا از برنامه‌ها | Ask apps to caption sounds | `accessibility.showSounds` |
| دسترس‌پذیری | ضخامت کناره‌های کادر تمرکز (پیکسل) | Focus border width (px) | `accessibility.focusWidth` |
| دسترس‌پذیری | ضخامت بالا و پایین کادر تمرکز (پیکسل) | Focus border height (px) | `accessibility.focusHeight` |
| دسترس‌پذیری | مدت نمایش اعلان (ثانیه) | Notification duration (seconds) | `accessibility.messageDuration` |
| دسترس‌پذیری | ضخامت نشانگر متن (پیکسل) | Text cursor thickness (px) | `accessibility.caretWidth` |
| دسترس‌پذیری | کلیدهای چسبان | Sticky keys | `accessibility.stickyKeys` |
| دسترس‌پذیری | میانبر کلیدهای چسبان (پنج بار Shift) | Sticky keys shortcut (Shift five times) | `accessibility.stickyShortcut` |
| دسترس‌پذیری | صدای کلیدهای قفل | Toggle keys sounds | `accessibility.toggleKeys` |
| دسترس‌پذیری | میانبر صدای کلیدهای قفل (نگه داشتن Num Lock) | Toggle keys shortcut (hold Num Lock) | `accessibility.toggleShortcut` |
| دسترس‌پذیری | فیلتر کلیدها | Filter keys | `accessibility.filterKeys` |
| دسترس‌پذیری | میانبر فیلتر کلیدها (نگه داشتن Shift راست) | Filter keys shortcut (hold right Shift) | `accessibility.filterShortcut` |
| دسترس‌پذیری | کلیدهای ماوس | Mouse keys | `accessibility.mouseKeys` |
| دسترس‌پذیری | میانبر کلیدهای ماوس (Alt چپ + Shift چپ + Num Lock) | Mouse keys shortcut (left Alt + left Shift + Num Lock) | `accessibility.mouseKeysShortcut` |
| دسترس‌پذیری | پنهان کردن تصویرهای پس‌زمینه در صورت امکان | Hide background images where possible | `accessibility.hideBackgrounds` |
| دسترس‌پذیری | ترجیح توضیح صوتی در ویدئوها | Prefer audio descriptions in videos | `accessibility.audioDescription` |
| دسترس‌پذیری | صدای کلیدهای چسبان هنگام فشردن کلیدهای تغییردهنده | Sticky keys sound for modifier keys | `accessibility.stickySound` |
| دسترس‌پذیری | قفل شدن کلید تغییردهنده با دو بار فشردن | Lock modifier key when pressed twice | `accessibility.stickyLock` |
| دسترس‌پذیری | خاموش شدن کلیدهای چسبان با فشردن هم‌زمان دو کلید | Turn off Sticky keys when two keys are pressed together | `accessibility.stickyTwoKeysOff` |
| دسترس‌پذیری | صدای میانبر کلیدهای چسبان | Sound when the Sticky keys shortcut is used | `accessibility.stickyShortcutSound` |
| دسترس‌پذیری | صدای میانبر کلیدهای قفل | Sound when the Toggle keys shortcut is used | `accessibility.toggleShortcutSound` |
| دسترس‌پذیری | صدای کلیک فیلتر کلیدها | Filter keys click sound | `accessibility.filterClick` |
| دسترس‌پذیری | صدای میانبر فیلتر کلیدها | Sound when the Filter keys shortcut is used | `accessibility.filterShortcutSound` |
| دسترس‌پذیری | صدای میانبر کلیدهای ماوس | Sound when the Mouse keys shortcut is used | `accessibility.mouseKeysShortcutSound` |
| دسترس‌پذیری | افزایش سرعت کلیدهای ماوس با Ctrl و کاهش آن با Shift | Hold Ctrl to speed up and Shift to slow down Mouse keys | `accessibility.mouseKeysModifiers` |
| دسترس‌پذیری | استفاده از کلیدهای ماوس هنگام روشن بودن Num Lock | Use Mouse keys when Num Lock is on | `accessibility.mouseKeysNumLock` |
| دسترس‌پذیری | بیشترین سرعت کلیدهای ماوس | Mouse keys top speed | `accessibility.mouseKeysSpeed` |
| دسترس‌پذیری | زمان رسیدن کلیدهای ماوس به بیشترین سرعت (میلی‌ثانیه) | Mouse keys time to top speed (ms) | `accessibility.mouseKeysRamp` |
| دسترس‌پذیری | نمایش محل لمس (۰ خاموش، ۱ روشن، ۲ بزرگ‌تر) | Touch feedback (0 off, 1 on, 2 larger) | `accessibility.touchFeedback` |
| صدا | بلندی صدای خروجی | Output volume | `audio.volume` |
| صدا | بی‌صدا کردن خروجی | Mute output | `audio.mute` |
| دستگاه‌ها | سرعت نشانگر | Pointer speed | `mouse.speed` |
| دستگاه‌ها | نمایش محل نشانگر | Locate pointer | `mouse.locate` |
| دستگاه‌ها | پنهان کردن نشانگر هنگام تایپ | Hide pointer while typing | `mouse.hideTyping` |
| دستگاه‌ها | پیمایش عمودی | Vertical scrolling | `mouse.lines` |
| دستگاه‌ها | پیمایش افقی | Horizontal scrolling | `mouse.chars` |
| دستگاه‌ها | تأخیر تکرار کلید | Key repeat delay | `keyboard.delay` |
| دستگاه‌ها | سرعت تکرار کلید | Key repeat rate | `keyboard.rate` |
| دستگاه‌ها | زیرخط کلیدهای دسترسی | Underline access keys | `keyboard.cues` |
| دستگاه‌ها | انتقال نشانگر به دکمهٔ پیش‌فرض پنجره | Move pointer to default dialog button | `mouse.snap` |
| دستگاه‌ها | قفل کلیک برای کشیدن | ClickLock for dragging | `mouse.clickLock` |
| دستگاه‌ها | سایهٔ نشانگر | Pointer shadow | `mouse.shadow` |
| دستگاه‌ها | تأخیر مکث نشانگر (میلی‌ثانیه) | Hover delay (ms) | `mouse.hoverTime` |
| دستگاه‌ها | عرض محدودهٔ مکث (پیکسل) | Hover area width (px) | `mouse.hoverWidth` |
| دستگاه‌ها | ارتفاع محدودهٔ مکث (پیکسل) | Hover area height (px) | `mouse.hoverHeight` |
| دستگاه‌ها | اولویت پیمایش با صفحه‌کلید در برنامه‌های سازگار | Prefer keyboard navigation in supported apps | `keyboard.preference` |
| دستگاه‌ها | فاصلهٔ دو کلیک (میلی‌ثانیه) | Double-click interval (ms) | `mouse.doubleClickTime` |
| دستگاه‌ها | طول رد نشانگر (۰ یا ۱ خاموش) | Pointer trail length (0 or 1 off) | `mouse.trails` |
| دستگاه‌ها | افزایش دقت نشانگر | Enhance pointer precision | `mouse.precision` |
| دستگاه‌ها | جابه‌جایی دکمهٔ چپ و راست ماوس | Swap left and right mouse buttons | `mouse.swapButtons` |
| دستگاه‌ها | پیمایش پنجره‌های غیرفعال زیر نشانگر | Scroll inactive windows on hover | `mouse.hoverScroll` |
| دستگاه‌ها | زمان نگه داشتن برای قفل کلیک (میلی‌ثانیه) | ClickLock hold time (ms) | `mouse.clickLockTime` |
| دستگاه‌ها | عرض محدودهٔ دو کلیک (پیکسل) | Double-click area width (px) | `mouse.doubleClickWidth` |
| دستگاه‌ها | ارتفاع محدودهٔ دو کلیک (پیکسل) | Double-click area height (px) | `mouse.doubleClickHeight` |
| دستگاه‌ها | فاصلهٔ افقی پیش از شروع کشیدن (پیکسل) | Horizontal distance before dragging starts (px) | `mouse.dragWidth` |
| دستگاه‌ها | فاصلهٔ عمودی پیش از شروع کشیدن (پیکسل) | Vertical distance before dragging starts (px) | `mouse.dragHeight` |
| نمایشگر | هموارسازی لبه‌های حروف | Smooth font edges | `display.smoothing` |
| نمایشگر | کنتراست متن ClearType | ClearType text contrast | `display.clearTypeContrast` |
| نمایشگر | استفاده از ClearType در هموارسازی حروف | Use ClearType when smoothing fonts | `display.clearType` |
| نمایشگر | ترتیب زیرپیکسل RGB برای ClearType (خاموش یعنی BGR) | RGB subpixel order for ClearType (off for BGR) | `display.subpixelRgb` |
| شخصی‌سازی | پویانمایی فهرست‌های کشویی | Animate drop-down lists | `effects.comboAnimation` |
| شخصی‌سازی | پیمایش نرم در فهرست‌ها | Smooth scrolling in list boxes | `effects.smoothLists` |
| شخصی‌سازی | پویانمایی منوها | Animate menus | `effects.menuAnimation` |
| شخصی‌سازی | محو شدن منوهای متحرک به‌جای لغزش | Fade animated menus instead of sliding | `effects.menuFade` |
| شخصی‌سازی | محو شدن گزینهٔ انتخاب‌شدهٔ منو | Fade selected menu items | `effects.selectionFade` |
| شخصی‌سازی | پویانمایی راهنمای شناور | Animate tooltips | `effects.tooltipAnimation` |
| شخصی‌سازی | محو شدن راهنمای متحرک به‌جای لغزش | Fade animated tooltips instead of sliding | `effects.tooltipFade` |
| شخصی‌سازی | تأخیر باز شدن زیرمنو (میلی‌ثانیه) | Submenu delay (ms) | `effects.menuDelay` |
| شخصی‌سازی | سایه در پنجره‌های سازگار | Shadows on supported windows | `effects.dropShadow` |
| شخصی‌سازی | پویانمایی کوچک‌سازی و بازگردانی پنجره | Animate minimizing and restoring windows | `effects.windowAnimation` |
| شخصی‌سازی | نمایش نام بلند آیکون در چند سطر | Wrap long icon labels | `effects.iconWrap` |
| شخصی‌سازی | منوهای تخت در برنامه‌های کلاسیک | Flat menus in classic apps | `effects.flatMenus` |
| شخصی‌سازی | تراز منوهای بازشو از راست | Right-align pop-up menus | `effects.rightMenus` |
| شخصی‌سازی | برجسته کردن گزینه‌ها زیر نشانگر | Highlight items on hover | `effects.hotTracking` |
| شخصی‌سازی | طیف رنگی نوار عنوان در برنامه‌های کلاسیک | Gradient title bars in classic apps | `effects.gradientTitles` |
| سیستم | بوق هشدار سیستم | System warning beep | `system.beep` |
| سیستم | چیدمان خودکار پنجره‌ها | Snap windows | `system.arrange` |
| سیستم | چسباندن پنجره با کشیدن به لبهٔ نمایشگر | Snap by dragging to a screen edge | `system.dock` |
| سیستم | بازگرداندن اندازهٔ پنجره با کشیدن نوار عنوان | Restore maximized windows by dragging the title bar | `system.dragRestore` |
| سیستم | افزایش ارتفاع پنجره با تغییر اندازه تا لبهٔ نمایشگر | Expand vertically when resizing to a screen edge | `system.snapSize` |
| سیستم | نمایش محتوای پنجره هنگام کشیدن | Show window contents while dragging | `system.dragContent` |
| سیستم | فعال شدن پنجره زیر نشانگر | Activate windows on hover | `system.hoverActivate` |
| سیستم | آوردن پنجرهٔ فعال‌شده با مکث به جلو | Bring hover-activated windows to front | `system.hoverRaise` |
| سیستم | تأخیر فعال شدن پنجره با مکث (میلی‌ثانیه) | Window activation delay on hover (ms) | `system.hoverDelay` |
| سیستم | تعداد چشمک‌های دکمهٔ نوار وظیفه | Taskbar button flash count | `system.flashCount` |
| سیستم | زمان انتظار محافظ صفحه (ثانیه، ۰ یعنی تعیین نشده) | Screen saver wait time (seconds, 0 not set) | `system.screenSaverDelay` |
| سیستم | خاموش شدن نمایشگر هنگام اتصال به برق (ثانیه، ۰ یعنی هرگز) | Turn off screen when plugged in (seconds, 0 never) | `power.screenOffPlugged` |
| سیستم | خاموش شدن نمایشگر با باتری (ثانیه، ۰ یعنی هرگز) | Turn off screen on battery (seconds, 0 never) | `power.screenOffBattery` |
| سیستم | خواب رایانه هنگام اتصال به برق (ثانیه، ۰ یعنی هرگز) | Sleep when plugged in (seconds, 0 never) | `power.sleepPlugged` |
| سیستم | خواب رایانه با باتری (ثانیه، ۰ یعنی هرگز) | Sleep on battery (seconds, 0 never) | `power.sleepBattery` |

## ۷ گروه اطلاعات خواندنی

| گروه | نام فارسی | نام انگلیسی | شناسه |
|---|---|---|---|
| نمایشگر | نمایشگرهای فعال | Active displays | `info.display` |
| شبکه و اینترنت | نوع اتصال | Connection type | `info.network` |
| سیستم | بیلد ویندوز | Windows build | `info.build` |
| سیستم | حافظهٔ فیزیکی | Physical memory | `info.memory` |
| سیستم | فضای آزاد درایو سیستم | Free space on system drive | `info.storage` |
| سیستم | منبع تغذیه | Power source | `info.power` |
| سیستم | درصد باتری | Battery level | `info.battery` |

## ۴ راهنمای دستی

| گروه | نام فارسی | نام انگلیسی | شناسه |
|---|---|---|---|
| صدا | صدای کلاسیک | Classic sound panel | `manual.audio` |
| دستگاه‌ها | تنظیمات پیشرفتهٔ ماوس | Advanced mouse settings | `manual.mouse` |
| دستگاه‌ها | تنظیمات تکرار کلید | Keyboard repeat settings | `manual.keyboard` |
| سیستم | طرح‌های برق | Power plans | `manual.power` |

## ۱۹ مقصد داخلی

| گروه | نام فارسی | نام انگلیسی | شناسه |
|---|---|---|---|
| دسترس‌پذیری | دسترس‌پذیری | Accessibility | `accessibility` |
| حساب‌ها | حساب‌ها | Accounts | `accounts` |
| برنامه‌ها | برنامه‌ها | Apps | `apps` |
| صدا | صدا | Audio | `audio` |
| خودکارسازی | خودکارسازی | Automations | `automations` |
| دستگاه‌ها | دستگاه‌ها | Devices | `devices` |
| عیب‌یابی | عیب‌یابی | Diagnostics | `diagnostics` |
| نمایشگر | نمایشگر | Display | `display` |
| بازی | بازی | Gaming | `gaming` |
| تاریخچه | تاریخچه | History | `history` |
| خانه | خانه | Home | `home` |
| زمان و زبان | زمان و زبان | Time & language | `language` |
| شبکه و اینترنت | شبکه و اینترنت | Network & internet | `network` |
| شخصی‌سازی | شخصی‌سازی | Personalization | `personalization` |
| ترجیحات برنامه | ترجیحات برنامه | Preferences | `preferences` |
| حریم خصوصی و امنیت | حریم خصوصی و امنیت | Privacy & security | `privacy` |
| پروفایل‌ها | پروفایل‌ها | Profiles | `profiles` |
| سیستم | سیستم | System | `system` |
| به‌روزرسانی ویندوز | به‌روزرسانی ویندوز | Windows Update | `updates` |

## ۱۷۹ پیوند به تنظیمات ویندوز

| گروه | نام فارسی | نام انگلیسی | شناسه |
|---|---|---|---|
| دسترس‌پذیری | اندازهٔ متن | Text size | `easeofaccess-display` |
| دسترس‌پذیری | جلوه‌های بصری | Visual effects | `easeofaccess-visualeffects` |
| دسترس‌پذیری | نشانگر ماوس و لمس | Mouse pointer & touch | `easeofaccess-mousepointer` |
| دسترس‌پذیری | ذره‌بین | Magnifier | `easeofaccess-magnifier` |
| دسترس‌پذیری | فیلترهای رنگ | Color filters | `easeofaccess-colorfilter` |
| دسترس‌پذیری | پوسته‌های کنتراست | Contrast themes | `easeofaccess-highcontrast` |
| دسترس‌پذیری | راوی | Narrator | `easeofaccess-narrator` |
| دسترس‌پذیری | دسترس‌پذیری صدا | Audio accessibility | `easeofaccess-audio` |
| دسترس‌پذیری | زیرنویس | Captions | `easeofaccess-closedcaptioning` |
| دسترس‌پذیری | دسترس‌پذیری صفحه‌کلید | Keyboard accessibility | `easeofaccess-keyboard` |
| دسترس‌پذیری | کلیدهای ماوس | Mouse keys | `easeofaccess-mouse` |
| دسترس‌پذیری | کنترل با چشم | Eye control | `easeofaccess-eyecontrol` |
| دسترس‌پذیری | دستگاه‌های شنوایی | Hearing devices | `easeofaccess-hearingaids` |
| دسترس‌پذیری | دسترسی صوتی | Voice access | `easeofaccess-speechrecognition` |
| دسترس‌پذیری | نشانگر متن | Text cursor | `easeofaccess-cursor` |
| حساب‌ها | اطلاعات شما | Your info | `yourinfo` |
| حساب‌ها | گزینه‌های ورود | Sign-in options | `signinoptions` |
| حساب‌ها | ایمیل و حساب‌ها | Email & accounts | `emailandaccounts` |
| حساب‌ها | کاربران دیگر | Other users | `otherusers` |
| حساب‌ها | دسترسی کاری یا آموزشی | Access work or school | `workplace` |
| حساب‌ها | پشتیبان‌گیری ویندوز | Windows backup | `sync` |
| حساب‌ها | بسته‌های پیکربندی سازمان | Organization provisioning packages | `workplace-provisioning` |
| حساب‌ها | تنظیمات کیوسک | Kiosk settings | `assignedaccess` |
| حساب‌ها | قفل پویا | Dynamic lock | `signinoptions-dynamiclock` |
| حساب‌ها | گروه خانواده | Family group | `family-group` |
| برنامه‌ها | برنامه‌های نصب‌شده | Installed apps | `appsfeatures` |
| برنامه‌ها | برنامه‌های پیش‌فرض | Default apps | `defaultapps` |
| برنامه‌ها | برنامه‌های راه‌اندازی | Startup apps | `startupapps` |
| برنامه‌ها | ویژگی‌های اختیاری | Optional features | `optionalfeatures` |
| برنامه‌ها | برنامه‌های وب‌سایت‌ها | Apps for websites | `appsforwebsites` |
| برنامه‌ها | پخش ویدئو | Video playback | `videoplayback` |
| برنامه‌ها | نقشه‌های آفلاین | Offline maps | `maps` |
| برنامه‌ها | افزونه‌های برنامه | App extensions | `extras` |
| برنامه‌ها | اشتراک‌گذاری میان دستگاه‌ها | Share across devices | `crossdevice` |
| صدا | تنظیمات صدا | Sound settings | `sound` |
| صدا | همهٔ دستگاه‌های صوتی | All sound devices | `sound-devices` |
| صدا | میکسر صدا | Volume mixer | `apps-volume` |
| صدا | ورودی میکروفون | Microphone input | `sound-defaultinputproperties` |
| صدا | خروجی پیش‌فرض صدا | Default audio output | `sound-defaultoutputproperties` |
| دستگاه‌ها | تنظیمات بیشتر ماوس | More mouse settings | `mousetouchpad` |
| دستگاه‌ها | صفحهٔ لمسی لپ‌تاپ | Touchpad | `devices-touchpad` |
| دستگاه‌ها | بلوتوث | Bluetooth | `bluetooth` |
| دستگاه‌ها | دستگاه‌های متصل | Connected devices | `connecteddevices` |
| دستگاه‌ها | چاپگرها و اسکنرها | Printers & scanners | `printers` |
| دستگاه‌ها | دوربین‌ها | Cameras | `camera` |
| دستگاه‌ها | قلم و جوهر ویندوز | Pen & Windows Ink | `pen` |
| دستگاه‌ها | دستگاه‌های USB | USB devices | `usb` |
| دستگاه‌ها | پخش خودکار | AutoPlay | `autoplay` |
| دستگاه‌ها | لمس | Touch | `devices-touch` |
| دستگاه‌ها | دکمهٔ میانبر قلم | Pen shortcut button | `pen-button` |
| دستگاه‌ها | کنترل چرخان سرفیس | Surface Dial | `wheel` |
| دستگاه‌ها | دستگاه‌های همراه | Mobile devices | `mobile-devices` |
| نمایشگر | تنظیمات نمایشگر | Display settings | `win.display` |
| نمایشگر | نمایش پیشرفته | Advanced display | `display-advanced` |
| نمایشگر | ترجیحات گرافیک | Graphics preferences | `display-advancedgraphics` |
| نمایشگر | نور شب | Night light | `nightlight` |
| نمایشگر | چرخش صفحه | Screen rotation | `screenrotation` |
| نمایشگر | تنظیمات پیش‌فرض گرافیک | Default graphics settings | `display-advancedgraphics-default` |
| بازی | نوار بازی | Game Bar | `gaming-gamebar` |
| بازی | ضبط بازی | Captures | `gaming-gamedvr` |
| بازی | حالت بازی | Game Mode | `gaming-gamemode` |
| بازی | حالت ایکس‌باکس | Xbox mode | `gaming-fullscreen` |
| بازی | قطع اعلان‌ها هنگام بازی | Silence notifications during games | `quietmomentsgame` |
| زمان و زبان | تاریخ و ساعت | Date & time | `dateandtime` |
| زمان و زبان | زبان و منطقه | Language & region | `regionlanguage` |
| زمان و زبان | قالب منطقه‌ای | Regional format | `regionformatting` |
| زمان و زبان | تایپ | Typing | `typing` |
| زمان و زبان | تنظیمات پیشرفتهٔ صفحه‌کلید | Advanced keyboard settings | `keyboard-advanced` |
| زمان و زبان | تنظیمات گفتار | Speech settings | `speech` |
| زمان و زبان | پیشنهاد واژه هنگام تایپ | Hardware keyboard suggestions | `devicestyping-hwkbtextsuggestions` |
| زمان و زبان | روش ورودی ژاپنی | Japanese IME | `regionlanguage-jpnime` |
| زمان و زبان | روش ورودی بوپوموفو | Bopomofo IME | `regionlanguage-bpmfime` |
| زمان و زبان | روش ورودی کانگ‌جیه | Cangjie IME | `regionlanguage-cangjieime` |
| زمان و زبان | روش ورودی عبارات کاربر ووبی | Wubi user phrases IME | `regionlanguage-chsime-wubi-udp` |
| زمان و زبان | روش ورودی کوئیک | Quick IME | `regionlanguage-quickime` |
| زمان و زبان | روش ورودی کره‌ای | Korean IME | `regionlanguage-korime` |
| زمان و زبان | روش ورودی پین‌یین | Pinyin IME | `regionlanguage-chsime-pinyin` |
| زمان و زبان | روش ورودی واژه‌نامهٔ پین‌یین | Pinyin lexicon IME | `regionlanguage-chsime-pinyin-domainlexicon` |
| زمان و زبان | روش ورودی کلیدهای پین‌یین | Pinyin keys IME | `regionlanguage-chsime-pinyin-keyconfig` |
| زمان و زبان | روش ورودی عبارات کاربر پین‌یین | Pinyin user phrases IME | `regionlanguage-chsime-pinyin-udp` |
| زمان و زبان | روش ورودی ووبی | Wubi IME | `regionlanguage-chsime-wubi` |
| شبکه و اینترنت | وضعیت شبکه | Network status | `network-status` |
| شبکه و اینترنت | وای‌فای | Wi-Fi | `network-wifi` |
| شبکه و اینترنت | شبکه‌های شناخته‌شده | Known networks | `network-wifisettings` |
| شبکه و اینترنت | اترنت | Ethernet | `network-ethernet` |
| شبکه و اینترنت | شبکهٔ خصوصی مجازی | VPN | `network-vpn` |
| شبکه و اینترنت | پراکسی | Proxy | `network-proxy` |
| شبکه و اینترنت | حالت هواپیما | Airplane mode | `network-airplanemode` |
| شبکه و اینترنت | نقطهٔ اتصال همراه | Mobile hotspot | `network-mobilehotspot` |
| شبکه و اینترنت | تنظیمات پیشرفتهٔ شبکه | Advanced network settings | `network-advancedsettings` |
| شبکه و اینترنت | شبکهٔ همراه و سیم‌کارت | Cellular & SIM | `network-cellular` |
| شبکه و اینترنت | اتصال شماره‌گیری | Dial-up connections | `network-dialup` |
| شبکه و اینترنت | دسترسی مستقیم سازمانی | DirectAccess | `network-directaccess` |
| شبکه و اینترنت | پیکربندی سازمانی وای‌فای | Wi-Fi provisioning | `wifi-provisioning` |
| شخصی‌سازی | تنظیمات شخصی‌سازی | Personalization settings | `win.personalization` |
| شخصی‌سازی | پس‌زمینهٔ دسکتاپ | Desktop background | `personalization-background` |
| شخصی‌سازی | رنگ‌ها | Colors | `personalization-colors` |
| شخصی‌سازی | صفحهٔ قفل | Lock screen | `lockscreen` |
| شخصی‌سازی | منوی شروع | Start menu | `personalization-start` |
| شخصی‌سازی | نوار وظیفه | Taskbar | `taskbar` |
| شخصی‌سازی | پوسته‌ها | Themes | `themes` |
| شخصی‌سازی | قلم‌های ویندوز | Fonts | `fonts` |
| شخصی‌سازی | پوشه‌های منوی شروع | Start menu folders | `personalization-start-places` |
| شخصی‌سازی | تنظیمات کلید کوپایلت | Copilot key preferences | `personalization-textinput-copilot-hardwarekey` |
| شخصی‌سازی | نورپردازی پویا | Dynamic lighting | `personalization-lighting` |
| شخصی‌سازی | پوسته‌های ورودی متن | Text input themes | `personalization-textinput` |
| شخصی‌سازی | صفحه‌کلید لمسی | Touch keyboard | `personalization-touchkeyboard` |
| شخصی‌سازی | نحوهٔ استفاده از دستگاه | Device usage | `deviceusage` |
| حریم خصوصی و امنیت | حریم خصوصی عمومی | General privacy | `win.privacy` |
| حریم خصوصی و امنیت | امنیت ویندوز | Windows Security | `windowsdefender` |
| حریم خصوصی و امنیت | رمزگذاری دستگاه | Device encryption | `deviceencryption` |
| حریم خصوصی و امنیت | یافتن دستگاه من | Find my device | `findmydevice` |
| حریم خصوصی و امنیت | دسترسی به مکان | Location access | `privacy-location` |
| حریم خصوصی و امنیت | دسترسی به دوربین | Camera access | `privacy-webcam` |
| حریم خصوصی و امنیت | دسترسی میکروفون | Microphone access | `privacy-microphone` |
| حریم خصوصی و امنیت | دسترسی به اعلان‌ها | Notification access | `privacy-notifications` |
| حریم خصوصی و امنیت | دسترسی به اطلاعات حساب | Account info access | `privacy-accountinfo` |
| حریم خصوصی و امنیت | دسترسی به مخاطبان | Contacts access | `privacy-contacts` |
| حریم خصوصی و امنیت | دسترسی به تقویم | Calendar access | `privacy-calendar` |
| حریم خصوصی و امنیت | دسترسی به اسناد | Documents access | `privacy-documents` |
| حریم خصوصی و امنیت | دسترسی به بارگیری‌ها | Downloads access | `privacy-downloadsfolder` |
| حریم خصوصی و امنیت | دسترسی به تصاویر | Pictures access | `privacy-pictures` |
| حریم خصوصی و امنیت | دسترسی به ویدئوها | Videos access | `privacy-videos` |
| حریم خصوصی و امنیت | تشخیص و بازخورد | Diagnostics & feedback | `privacy-feedback` |
| حریم خصوصی و امنیت | مجوزهای جست‌وجو | Search permissions | `search-permissions` |
| حریم خصوصی و امنیت | سابقهٔ فعالیت | Activity history | `privacy-activityhistory` |
| حریم خصوصی و امنیت | دسترسی به اطلاعات عیب‌یابی | App diagnostics access | `privacy-appdiagnostics` |
| حریم خصوصی و امنیت | دانلود خودکار پرونده‌ها | Automatic file downloads | `privacy-automaticfiledownloads` |
| حریم خصوصی و امنیت | دسترسی به سابقهٔ تماس | Call history access | `privacy-callhistory` |
| حریم خصوصی و امنیت | دسترسی ایمیل | Email access | `privacy-email` |
| حریم خصوصی و امنیت | دسترسی ردیاب چشم | Eye tracker access | `privacy-eyetracker` |
| حریم خصوصی و امنیت | دسترسی به سیستم فایل | File system access | `privacy-broadfilesystemaccess` |
| حریم خصوصی و امنیت | دسترسی ضبط صفحه | Screen capture access | `privacy-graphicscaptureprogrammatic` |
| حریم خصوصی و امنیت | قاب تصویربرداری از صفحه | Screenshot borders | `privacy-graphicscapturewithoutborder` |
| حریم خصوصی و امنیت | حریم خصوصی دست‌نویس و تایپ | Inking and typing privacy | `privacy-speechtyping` |
| حریم خصوصی و امنیت | دسترسی به پیام‌ها | Messaging access | `privacy-messaging` |
| حریم خصوصی و امنیت | دسترسی حسگر حرکت | Motion sensor access | `privacy-motion` |
| حریم خصوصی و امنیت | دسترسی به پوشهٔ موسیقی | Music library access | `privacy-musiclibrary` |
| حریم خصوصی و امنیت | دسترسی سایر دستگاه‌ها | Other device access | `privacy-customdevices` |
| حریم خصوصی و امنیت | دسترسی تماس تلفنی | Phone call access | `privacy-phonecalls` |
| حریم خصوصی و امنیت | دسترسی ارتباط بی‌سیم | Wireless radio access | `privacy-radios` |
| حریم خصوصی و امنیت | تشخیص گفتار آنلاین | Online speech recognition | `privacy-speech` |
| حریم خصوصی و امنیت | دسترسی به وظایف | Task access | `privacy-tasks` |
| حریم خصوصی و امنیت | فعال‌سازی صوتی | Voice activation | `privacy-voiceactivation` |
| حریم خصوصی و امنیت | جست‌وجوی ویندوز | Windows Search | `search` |
| حریم خصوصی و امنیت | جزئیات جست‌وجو | Search details | `search-moredetails` |
| حریم خصوصی و امنیت | تشخیص حضور | Presence sensing | `presence` |
| سیستم | دربارهٔ این رایانه | About this PC | `about` |
| سیستم | برق و باتری | Power & battery | `powersleep` |
| سیستم | پیشنهادهای کاهش مصرف انرژی | Energy recommendations | `energyrecommendations` |
| سیستم | صرفه‌جویی در انرژی | Energy saver | `batterysaver` |
| سیستم | مصرف باتری | Battery usage | `batterysaver-usagedetails` |
| سیستم | ذخیره‌سازی | Storage | `storagesense` |
| سیستم | پاک‌سازی خودکار حافظه | Storage Sense | `storagepolicies` |
| سیستم | پیشنهادهای پاک‌سازی | Cleanup recommendations | `storagerecommendations` |
| سیستم | دیسک‌ها و پارتیشن‌ها | Disks & volumes | `disksandvolumes` |
| سیستم | محل ذخیرهٔ محتوای تازه | Where new content is saved | `savelocations` |
| سیستم | اعلان‌ها | Notifications | `notifications` |
| سیستم | چندوظیفگی | Multitasking | `multitasking` |
| سیستم | کلیپ‌بورد | Clipboard | `clipboard` |
| سیستم | نمایش بی‌سیم روی این رایانه | Projecting to this PC | `project` |
| سیستم | دسکتاپ از راه دور | Remote Desktop | `remotedesktop` |
| سیستم | فعال‌سازی ویندوز | Windows activation | `activation` |
| سیستم | رفع مشکلات ویندوز | Troubleshooting | `troubleshoot` |
| سیستم | گزینه‌های بازیابی | Recovery options | `recovery` |
| سیستم | ترجیحات ذخیرهٔ باتری | Battery saver preferences | `batterysaver-settings` |
| سیستم | قطع اعلان‌ها هنگام ارائه | Silence notifications during projection | `quietmomentspresentation` |
| سیستم | زمان‌بندی ساعات سکوت | Schedule quiet hours | `quietmomentsscheduled` |
| سیستم | قوانین مزاحم نشوید | Do not disturb rules | `quiethours` |
| سیستم | تنظیمات توسعه‌دهندگان | Developer settings | `developers` |
| به‌روزرسانی ویندوز | تنظیمات به‌روزرسانی ویندوز | Check Windows Update settings | `windowsupdate` |
| به‌روزرسانی ویندوز | سابقهٔ به‌روزرسانی | Update history | `windowsupdate-history` |
| به‌روزرسانی ویندوز | ساعت‌های فعالیت | Active hours | `windowsupdate-activehours` |
| به‌روزرسانی ویندوز | گزینه‌های پیشرفتهٔ به‌روزرسانی | Advanced update options | `windowsupdate-options` |
| به‌روزرسانی ویندوز | به‌روزرسانی‌های اختیاری | Optional updates | `windowsupdate-optionalupdates` |
| به‌روزرسانی ویندوز | بهینه‌سازی تحویل | Delivery Optimization | `delivery-optimization` |
| به‌روزرسانی ویندوز | پایش فعالیت تحویل | Delivery activity monitor | `delivery-optimization-activity` |
| به‌روزرسانی ویندوز | گزینه‌های پیشرفتهٔ تحویل | Advanced delivery options | `delivery-optimization-advanced` |
| به‌روزرسانی ویندوز | برنامهٔ اینسایدر ویندوز | Windows Insider Program | `windowsinsider` |
