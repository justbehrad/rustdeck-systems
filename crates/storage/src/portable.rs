//! Portable profiles are definitions, never executable plans.
use domain::{Profile, Setting, is_portable, validate_profile};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

const LIMIT: usize = 256 * 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct FileProfile {
    schema_version: u32,
    name: String,
    settings: Vec<FileSetting>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSetting {
    id: String,
    target: String,
    value: FileValue,
}

// Deserialize typed objects here instead of serde_json::Value. This also rejects
// duplicate fields in nested scroll values instead of accepting the last key.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum FileValue {
    Bool(bool),
    Count(u32),
    Page { mode: PageMode },
    Lines { mode: LinesMode, count: u32 },
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum PageMode {
    Page,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum LinesMode {
    Lines,
}

pub fn decode(bytes: &[u8]) -> Result<Profile, String> {
    if bytes.len() > LIMIT {
        return Err("2: Profile exceeds 256 KiB.".into());
    }
    let file: FileProfile = serde_json::from_slice(bytes).map_err(|e| {
        format!(
            "2: Invalid profile syntax or field on line {}, column {}.",
            e.line(),
            e.column()
        )
    })?;
    if file.schema_version != 1 {
        return Err("2: Unsupported profile version.".into());
    }
    let settings = file
        .settings
        .into_iter()
        .map(|row| {
            let value = match row.value {
                FileValue::Bool(b) => json!(b),
                FileValue::Count(n) => json!(n),
                FileValue::Page {
                    mode: PageMode::Page,
                } => json!({"mode":"page"}),
                FileValue::Lines {
                    mode: LinesMode::Lines,
                    count,
                } => json!({"mode":"lines","count":count}),
            };
            Setting {
                id: row.id,
                target: row.target,
                value,
            }
        })
        .collect();
    let profile = Profile {
        name: file.name,
        settings,
    };
    validate_profile(&profile, true)?;
    Ok(profile)
}

pub fn read(path: &Path) -> Result<Profile, String> {
    let file = File::open(path).map_err(|_| "3: Cannot open the profile file.")?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("2: Select a regular profile file.".into());
    }
    let mut bytes = Vec::new();
    file.take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "3: Cannot read the profile file.")?;
    decode(&bytes)
}

pub fn encode(profile: &Profile) -> Result<Vec<u8>, String> {
    validate_profile(profile, false)?;
    let mut settings = profile.settings.clone();
    let mut map = BTreeMap::new();
    let reserved: BTreeSet<_> = settings
        .iter()
        .filter(|s| is_portable(&s.target))
        .map(|s| s.target.clone())
        .collect();
    let mut index = 0;
    for setting in &mut settings {
        if setting.id.starts_with("audio.") && !is_portable(&setting.target) {
            setting.target = map
                .entry(setting.target.clone())
                .or_insert_with(|| {
                    loop {
                        index += 1;
                        let placeholder = format!("output:{index}");
                        if !reserved.contains(&placeholder) {
                            break placeholder;
                        }
                    }
                })
                .clone();
        }
    }
    let bytes = serde_json::to_vec_pretty(
        &json!({"schemaVersion":1,"name":profile.name,"settings":settings}),
    )
    .map_err(|_| "Could not serialize profile.")?;
    if bytes.len() > LIMIT {
        return Err("2: Profile exceeds 256 KiB.".into());
    }
    Ok(bytes)
}

pub fn write(profile: &Profile, path: &Path, overwrite: bool) -> Result<(), String> {
    let bytes = encode(profile)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = NamedTempFile::new_in(parent).map_err(|_| "3: Cannot save in this location.")?;
    temp.write_all(&bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|_| "3: Could not finish writing this profile.")?;
    if overwrite {
        temp.persist(path)
    } else {
        temp.persist_noclobber(path)
    }
    .map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            "4: Confirm replacement of the existing file."
        } else {
            "3: Could not save the profile file."
        }
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknowns_duplicates_and_oversize() {
        let template = r#"{"schemaVersion":1,"name":"P","settings":[{"id":"mouse.lines","target":"user","value":{"mode":"lines","count":2}}]}"#;
        assert!(decode(template.as_bytes()).is_ok());
        for case in [
            template.replace(":1,", ":2,"),
            template.replace("mouse.lines", "unknown"),
            template.replace("user", "output:1"),
            template.replace("\"count\":2", "\"count\":0.0"),
            template.replace("\"count\":2", "\"count\":2,\"count\":3"),
            template.replace("\"count\":2", "\"count\":2,\"registry\":\"HKCU\""),
            template.replace("\"name\"", "\"exec\":true,\"name\""),
            template.replace("\"id\"", "\"id\":\"mouse.speed\",\"id\""),
            template.replace(
                "]}",
                " ,{\"id\":\"mouse.lines\",\"target\":\"user\",\"value\":{\"mode\":\"page\"}}]}",
            ),
            template.replace("\"P\"", "\"  \""),
            template.replace("\"P\"", &format!("\"{}\"", "a".repeat(LIMIT))),
        ] {
            assert!(
                decode(case.as_bytes()).is_err(),
                "Accepted {}",
                &case[..case.len().min(120)]
            )
        }
        let mut profile = decode(template.as_bytes()).unwrap();
        profile.settings[0].value = json!({"mode":"page"});
        assert_eq!(decode(&encode(&profile).unwrap()).unwrap(), profile);
    }

    #[test]
    fn hidden_device_ids_stay_local_and_outputs_remain_distinct() {
        let p = Profile {
            name: "profile".into(),
            settings: vec![
                Setting {
                    id: "audio.volume".into(),
                    target: "A-secret".into(),
                    value: json!(32),
                },
                Setting {
                    id: "audio.mute".into(),
                    target: "A-secret".into(),
                    value: json!(true),
                },
                Setting {
                    id: "audio.volume".into(),
                    target: "B-secret".into(),
                    value: json!(80),
                },
                Setting {
                    id: "audio.volume".into(),
                    target: "output:1".into(),
                    value: json!(5),
                },
            ],
        };
        let encoded = encode(&p).unwrap();
        assert!(!String::from_utf8_lossy(&encoded).contains("secret"));
        let loaded = decode(&encoded).unwrap();
        assert_eq!(
            loaded
                .settings
                .iter()
                .map(|s| s.target.as_str())
                .collect::<Vec<_>>(),
            ["output:2", "output:2", "output:3", "output:1"]
        );
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("نمونه space.json");
        write(&p, &path, false).unwrap();
        assert!(write(&p, &path, false).unwrap_err().starts_with("4:"));
        assert_eq!(read(&path).unwrap(), loaded);
        write(&p, &path, true).unwrap();
    }
}
