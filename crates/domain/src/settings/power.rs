//! Active plan values. Choices correspond to Windows power setting indexes,
//! not the underlying POWER_ACTION enum. Seconds are limited to one day.
use super::{Label, Spec, choice, number, switch};

const TIMERS: &[Label] = &[
    ("Disabled", "غیرفعال"),
    ("Enabled", "فعال"),
    ("Important timers only", "فقط زمان‌سنج‌های مهم"),
];
const PCIE: &[Label] = &[
    ("Off", "خاموش"),
    ("Moderate savings", "صرفه‌جویی متوسط"),
    ("Maximum savings", "بیشترین صرفه‌جویی"),
];
const BOOST: &[Label] = &[
    ("Disabled", "غیرفعال"),
    ("Enabled", "فعال"),
    ("Aggressive", "تهاجمی"),
    ("Efficient enabled", "فعال و کم‌مصرف"),
    ("Efficient aggressive", "تهاجمی و کم‌مصرف"),
    (
        "Aggressive at guaranteed performance",
        "تهاجمی در سطح عملکرد تضمین‌شده",
    ),
    (
        "Efficient aggressive at guaranteed performance",
        "تهاجمی و کم‌مصرف در سطح عملکرد تضمین‌شده",
    ),
];
const LID: &[Label] = &[
    ("Do nothing", "بدون تغییر"),
    ("Sleep", "خواب"),
    ("Hibernate", "خواب زمستانی"),
    ("Shut down", "خاموش کردن"),
];
const BUTTON: &[Label] = &[
    LID[0],
    LID[1],
    LID[2],
    LID[3],
    ("Turn off the display", "خاموش کردن نمایشگر"),
];

pub(super) const SETTINGS: &[Spec] = &[
    number("power.screenOffPlugged", 0, 86_400).scoped(),
    number("power.screenOffBattery", 0, 86_400).scoped(),
    number("power.sleepPlugged", 0, 86_400).scoped(),
    number("power.sleepBattery", 0, 86_400).scoped(),
    number("power.lockDisplayPlugged", 0, 86_400).scoped(),
    number("power.lockDisplayBattery", 0, 86_400).scoped(),
    number("power.dimAfterPlugged", 0, 86_400).scoped(),
    number("power.dimAfterBattery", 0, 86_400).scoped(),
    number("power.dimBrightnessPlugged", 0, 100).scoped(),
    number("power.dimBrightnessBattery", 0, 100).scoped(),
    switch("power.adaptiveDisplayPlugged").scoped(),
    switch("power.adaptiveDisplayBattery").scoped(),
    switch("power.adaptiveBrightnessPlugged").scoped(),
    switch("power.adaptiveBrightnessBattery").scoped(),
    number("power.diskIdlePlugged", 0, 86_400).scoped(),
    number("power.diskIdleBattery", 0, 86_400).scoped(),
    number("power.hibernateAfterPlugged", 0, 86_400).scoped(),
    number("power.hibernateAfterBattery", 0, 86_400).scoped(),
    choice("power.wakeTimersPlugged", TIMERS).scoped(),
    choice("power.wakeTimersBattery", TIMERS).scoped(),
    choice("power.pcieSavingsPlugged", PCIE).scoped(),
    choice("power.pcieSavingsBattery", PCIE).scoped(),
    number("power.cpuMinPlugged", 0, 100).scoped(),
    number("power.cpuMinBattery", 0, 100).scoped(),
    number("power.cpuMaxPlugged", 0, 100).scoped(),
    number("power.cpuMaxBattery", 0, 100).scoped(),
    number("power.cpuEnergyPlugged", 0, 100).scoped(),
    number("power.cpuEnergyBattery", 0, 100).scoped(),
    choice("power.cpuBoostPlugged", BOOST).scoped(),
    choice("power.cpuBoostBattery", BOOST).scoped(),
    choice("power.lidClosePlugged", LID).scoped(),
    choice("power.lidCloseBattery", LID).scoped(),
    choice("power.powerButtonPlugged", BUTTON).scoped(),
    choice("power.powerButtonBattery", BUTTON).scoped(),
    choice("power.sleepButtonPlugged", BUTTON).scoped(),
    choice("power.sleepButtonBattery", BUTTON).scoped(),
    number("power.saverBrightnessPlugged", 0, 100).scoped(),
    number("power.saverBrightnessBattery", 0, 100).scoped(),
    number("power.saverThresholdBattery", 0, 100).scoped(),
];
