//! Read-only comparison. Selected names survive sorting and external insertions.
use super::{App, Profile, Value, btn, choice, group, json, row, toggle};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Comparison {
    names: [String; 2],
    differences_only: bool,
}

impl Comparison {
    fn select(&mut self, side: usize, profile: &Profile) {
        if self.names[1 - side] == profile.name {
            self.names.swap(0, 1);
        } else {
            self.names[side].clone_from(&profile.name);
        }
    }

    fn indices(&self, profiles: &[Profile]) -> Option<[usize; 2]> {
        let [a, b] = self
            .names
            .each_ref()
            .map(|name| profiles.iter().position(|p| &p.name == name));
        Some([a?, b?])
    }
}

type Key<'a> = (&'a str, &'a str, Option<usize>);
type Pair<'a> = [Option<&'a Value>; 2];

fn compare<'a>(profiles: [&'a Profile; 2]) -> BTreeMap<Key<'a>, Pair<'a>> {
    let mut values = BTreeMap::new();
    for (side, profile) in profiles.into_iter().enumerate() {
        for setting in &profile.settings {
            // Portable output numbers are local to one export. Equal slot numbers
            // in two profiles provide no evidence that the hardware is the same.
            let scope = domain::is_portable(&setting.target).then_some(side);
            let key = (setting.id.as_str(), setting.target.as_str(), scope);
            values.entry(key).or_insert([None, None])[side] = Some(&setting.value);
        }
    }
    values
}

impl App {
    pub(super) fn compare_action(&mut self, cmd: &str, val: &str) -> Result<(), String> {
        let missing = || {
            self.t(
                "Select two saved profiles.",
                "دو پروفایل ذخیره‌شده را انتخاب کنید.",
            )
        };
        if self.profiles.len() < 2 {
            return Err(missing());
        }
        match cmd {
            "" => {
                self.edit.comparison.names =
                    [self.profiles[0].name.clone(), self.profiles[1].name.clone()];
                self.go("compare");
                self.focus = "compare-a".into();
            }
            "a" | "b" => {
                let selected = val
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| self.profiles.get(i))
                    .ok_or_else(missing)?;
                self.edit
                    .comparison
                    .select(usize::from(cmd == "b"), selected);
            }
            "swap" => self.edit.comparison.names.swap(0, 1),
            "differences" => self.edit.comparison.differences_only = super::on(val),
            _ => return Err(missing()),
        }
        Ok(())
    }

    pub fn compare_page(&self) -> Vec<Value> {
        let t = |en, fa| self.t(en, fa);
        let comparison = &self.edit.comparison;
        let Some([a, b]) = comparison.indices(&self.profiles) else {
            let buttons = if self.profiles.len() >= 2 {
                vec![btn("ed:compare", t("Choose again", "انتخاب دوباره"))]
            } else {
                vec![btn("nav:profiles", self.name("profiles"))]
            };
            return vec![group(
                "",
                vec![row(
                    "compare-empty",
                    t(
                        "A selected profile is unavailable.",
                        "یکی از پروفایل‌های انتخاب‌شده در دسترس نیست.",
                    ),
                    t(
                        "Save at least two profiles to compare them.",
                        "برای مقایسه، دست‌کم دو پروفایل ذخیره کنید.",
                    ),
                    buttons,
                )],
            )];
        };
        let values = compare([&self.profiles[a], &self.profiles[b]]);
        let names: Vec<_> = self.profiles.iter().map(|p| p.name.clone()).collect();
        let label_a = t("Profile A", "پروفایل اول");
        let label_b = t("Profile B", "پروفایل دوم");
        let filter = t("Differences only", "فقط تفاوت‌ها");
        let mut groups = vec![group(
            "",
            vec![
                row(
                    "compare-a",
                    &label_a,
                    "",
                    vec![choice("ed:compare:a", &label_a, a, names.clone())],
                ),
                row(
                    "compare-b",
                    &label_b,
                    "",
                    vec![choice("ed:compare:b", &label_b, b, names)],
                ),
                row(
                    "compare-filter",
                    &filter,
                    t(
                        "Read-only comparison of saved values.",
                        "مقایسهٔ مقادیر ذخیره‌شده فقط برای مشاهده است.",
                    ),
                    vec![
                        btn("ed:compare:swap", t("Swap profiles", "جابه‌جایی پروفایل‌ها")),
                        toggle(
                            "ed:compare:differences",
                            &filter,
                            comparison.differences_only,
                        ),
                    ],
                ),
            ],
        )];
        // Distinguish unplugged devices without exposing their persisted IDs.
        let mut targets = BTreeMap::new();
        for &(_, target, _) in values.keys() {
            if target != "user"
                && !domain::is_portable(target)
                && !self.outputs.iter().any(|o| o.id == target)
            {
                let number = targets.len() + 1;
                targets.entry(target).or_insert(number);
            }
        }
        let mut changed = Vec::new();
        let mut same = Vec::new();
        for (index, ((id, target, scope), pair)) in values.into_iter().enumerate() {
            let different = pair[0] != pair[1];
            if !different && comparison.differences_only {
                continue;
            }
            let mut literal = false;
            let sub = if target == "user" {
                String::new()
            } else if let Some(side) = scope {
                let number = target.trim_start_matches("output:");
                let label = if side == 0 { &label_a } else { &label_b };
                format!(
                    "{} {number} · {label}",
                    t("Unassigned output", "خروجی تعیین‌نشده")
                )
            } else if let Some(i) = targets.get(target) {
                format!("{} {i}", t("Disconnected output", "خروجی قطع شده"))
            } else {
                literal = true;
                self.output_name(target)
            };
            let [left, right] = pair.map(|v| v.map(|raw| self.display(id, raw)));
            let mut item = row(&format!("compare-item-{index}"), self.name(id), sub, vec![]);
            item["comparison"] =
                json!({"a":left,"b":right,"different":different,"literalTarget":literal});
            if different {
                changed.push(item)
            } else {
                same.push(item)
            }
        }
        if changed.is_empty() && same.is_empty() {
            let message =
                if self.profiles[a].settings.is_empty() && self.profiles[b].settings.is_empty() {
                    t("Both profiles are empty.", "هر دو پروفایل خالی هستند.")
                } else {
                    t(
                        "All saved values and targets match.",
                        "همهٔ مقادیر و مقصدهای ذخیره‌شده یکسان‌اند.",
                    )
                };
            groups.push(group("", vec![row("compare-empty", message, "", vec![])]));
        }
        if !changed.is_empty() {
            groups.push(group(
                format!("{} · {}", t("Differences", "تفاوت‌ها"), changed.len()),
                changed,
            ));
        }
        if !same.is_empty() {
            groups.push(group(
                format!("{} · {}", t("Matches", "مشابه‌ها"), same.len()),
                same,
            ));
        }
        groups
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::Setting;

    fn setting(id: &str, target: &str, value: Value) -> Setting {
        Setting {
            id: id.into(),
            target: target.into(),
            value,
        }
    }

    #[test]
    fn compares_by_id_and_exact_target_including_false_zero_and_page() {
        let mut first = Profile {
            name: "A".into(),
            settings: vec![
                setting("audio.volume", "output:1", json!(10)),
                setting("audio.mute", "device-a", json!(false)),
                setting("mouse.lines", "user", json!({"mode":"lines","count":0})),
                setting("mouse.chars", "user", json!(0)),
            ],
        };
        let mut second = first.clone();
        second.name = "B".into();
        second.settings[1].target = "device-b".into();
        second.settings[2].value = json!({"mode":"page"});
        second.settings.reverse();
        let rows = compare([&first, &second]);
        assert_eq!(rows.len(), 6);
        assert_eq!(
            rows[&("audio.mute", "device-a", None)],
            [Some(&json!(false)), None]
        );
        assert_eq!(
            rows[&("audio.mute", "device-b", None)],
            [None, Some(&json!(false))]
        );
        assert_eq!(rows[&("mouse.chars", "user", None)], [Some(&json!(0)); 2]);
        assert_eq!(rows.values().filter(|v| v[0] != v[1]).count(), 5);
        first.settings.clear();
        assert!(compare([&first, &first]).is_empty());
    }

    #[test]
    fn selection_survives_sort_and_rejects_removed_profiles() {
        let mut profiles = ["Alpha", "بتا", "Other"].map(|name| Profile {
            name: name.into(),
            settings: vec![],
        });
        let mut state = Comparison::default();
        state.select(0, &profiles[0]);
        state.select(1, &profiles[1]);
        state.select(0, &profiles[1]);
        assert_eq!(state.indices(&profiles), Some([1, 0]));
        profiles.reverse();
        assert_eq!(state.indices(&profiles), Some([1, 2]));
        assert_eq!(state.indices(&profiles[..2]), None);
    }
}
