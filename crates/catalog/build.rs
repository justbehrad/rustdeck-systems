use std::{collections::BTreeMap, env, fs, path::Path};

fn table(path: &str, fields: usize) -> BTreeMap<String, Vec<String>> {
    println!("cargo:rerun-if-changed={path}");
    let mut rows = BTreeMap::new();
    for line in fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let row: Vec<_> = line.split('\t').map(str::to_owned).collect();
        assert_eq!(row.len(), fields, "invalid row in {path} {line}");
        assert!(
            rows.insert(row[0].clone(), row).is_none(),
            "duplicate in {path} {line}"
        );
    }
    rows
}

fn main() {
    let en = table("../../assets/locales/en-US/catalog.tsv", 4);
    let fa = table("../../assets/locales/fa-IR/catalog.tsv", 4);
    let requirements = table("requirements.tsv", 3);
    let map = table("catalog.tsv", 7);
    assert!(map.keys().eq(en.keys()), "missing or extra English keys");
    assert!(map.keys().eq(fa.keys()), "missing or extra Persian keys");
    let mut out = String::from("static ENTRIES:&[Entry]=&[\n");
    // Preserve original page order.
    for line in fs::read_to_string("catalog.tsv")
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let id = line.split('\t').next().unwrap();
        let data = &map[id];
        let kind = &data[1];
        let category = &data[2];
        let route = &data[3];
        let suffix = (!data[4].is_empty()).then_some(&data[4]);
        let hardware = &data[5];
        let min_build = (!data[6].is_empty()).then(|| data[6].parse::<u32>().unwrap());
        let mut req = vec![String::new(); 2];
        if !hardware.is_empty() {
            req.clone_from_slice(&requirements[hardware][1..]);
        }
        if let Some(b) = min_build {
            for (s, prefix) in req
                .iter_mut()
                .zip(["Requires Windows build", "حداقل بیلد ویندوز"])
            {
                if !s.is_empty() {
                    s.push_str(" · ")
                }
                s.push_str(&format!("{prefix} {b}"));
            }
        }
        let mut titles = Vec::new();
        let mut aliases = Vec::new();
        let mut paths = Vec::new();
        for row in [&en[id], &fa[id]] {
            assert!(
                row.iter().all(|s| !s.trim().is_empty()),
                "empty translation for {id}"
            );
            titles.push(&row[1]);
            aliases.push(&row[2]);
            paths.push(&row[3]);
        }
        out.push_str(&format!("Entry{{id:{id:?},kind:{kind:?},category:{category:?},route:{route:?},suffix:{suffix:?},hardware:{hardware:?},min_build:{min_build:?},en:{:?},fa:{:?},alias:{aliases:?},breadcrumb:{paths:?},requirements:{req:?}}},\n",titles[0],titles[1]));
    }
    out.push_str("];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("catalog.rs"),
        out,
    )
    .unwrap();
}
