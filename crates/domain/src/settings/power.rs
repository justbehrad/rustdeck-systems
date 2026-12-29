//! Active plan values, plus the power mode and the plan itself. Choices correspond to
//! Windows power setting indexes, not the underlying POWER_ACTION enum. Seconds are
//! limited to one day.
use super::{Caution, Label, Spec, choice, number, switch};

/// Ordered from saving to speed, like Windows Settings.
const MODE: &[Label] = &[
    ("Best power efficiency", "بهترین بازدهی انرژی"),
    ("Balanced", "متعادل"),
    ("Best performance", "بهترین عملکرد"),
];
const PLAN: &[Label] = &[
    ("Power saver", "صرفه‌جویی در مصرف برق"),
    ("Balanced", "متعادل"),
    ("High performance", "عملکرد بالا"),
];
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
const COOLING: &[Label] = &[
    (
        "Slow the processor first (passive)",
        "ابتدا کاهش سرعت پردازنده (غیرفعال)",
    ),
    (
        "Speed up the fan first (active)",
        "ابتدا افزایش سرعت فن (فعال)",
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
/// Doing nothing would let an empty battery cut the power, so it is not offered. Every
/// position is therefore one below its Windows index.
const CRITICAL: &[Label] = &[LID[1], LID[2], LID[3]];

pub(super) const SETTINGS: &[Spec] = &[
    choice("power.modePlugged", MODE).scoped(),
    choice("power.modeBattery", MODE).scoped(),
    choice("power.plan", PLAN).scoped(),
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
    switch("power.hybridSleepPlugged").scoped(),
    switch("power.hybridSleepBattery").scoped(),
    choice("power.wakeTimersPlugged", TIMERS).scoped(),
    choice("power.wakeTimersBattery", TIMERS).scoped(),
    number("power.unattendedSleepPlugged", 0, 86_400).scoped(),
    number("power.unattendedSleepBattery", 0, 86_400).scoped(),
    switch("power.wakeSignInPlugged")
        .caution(Caution::Protection, false)
        .scoped(),
    switch("power.wakeSignInBattery")
        .caution(Caution::Protection, false)
        .scoped(),
    switch("power.awayModePlugged").scoped(),
    switch("power.awayModeBattery").scoped(),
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
    choice("power.coolingPlugged", COOLING).scoped(),
    choice("power.coolingBattery", COOLING).scoped(),
    choice("power.lidClosePlugged", LID).scoped(),
    choice("power.lidCloseBattery", LID).scoped(),
    choice("power.powerButtonPlugged", BUTTON).scoped(),
    choice("power.powerButtonBattery", BUTTON).scoped(),
    choice("power.sleepButtonPlugged", BUTTON).scoped(),
    choice("power.sleepButtonBattery", BUTTON).scoped(),
    number("power.lowLevelBattery", 3, 60).scoped(),
    choice("power.lowActionBattery", LID).scoped(),
    switch("power.lowNoticeBattery").scoped(),
    number("power.criticalLevelBattery", 2, 40).scoped(),
    choice("power.criticalActionBattery", CRITICAL).scoped(),
    number("power.saverBrightnessPlugged", 0, 100).scoped(),
    number("power.saverBrightnessBattery", 0, 100).scoped(),
    number("power.saverThresholdBattery", 0, 100).scoped(),
];

#[cfg(test)]
mod tests {
    use crate::{DraftChange, ObservedValue, caution, choices, settings::Caution};
    use serde_json::json;

    #[test]
    fn only_dropping_sign_in_after_sleep_is_a_loss_of_protection() {
        for id in ["power.wakeSignInPlugged", "power.wakeSignInBattery"] {
            let change = |from: bool, to: bool| DraftChange {
                before: ObservedValue {
                    id: id.into(),
                    target: "user".into(),
                    value: json!(from),
                    raw: json!({"scope":"plan","value":from}),
                    time: 1,
                },
                value: json!(to),
            };
            assert_eq!(caution(&change(true, false)), Some(Caution::Protection));
            assert_eq!(caution(&change(false, true)), None);
        }
    }

    #[test]
    fn a_critical_battery_always_leads_to_an_action() {
        let offered = |id| choices(id).unwrap().iter().any(|l| l.0 == "Do nothing");
        assert!(offered("power.lowActionBattery"));
        assert!(!offered("power.criticalActionBattery"));
    }
}
