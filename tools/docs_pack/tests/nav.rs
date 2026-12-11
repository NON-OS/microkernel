// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `docs/nav.json`: the reader takes exactly the agreed shape, and the
//! resolver places every page once or refuses.

use docs_pack::nav::{read, resolve, title_of, TASKS};

fn file(tasks: &[(&str, bool, &str)], generated: &str, refs: &str) -> String {
    let t: Vec<String> = tasks
        .iter()
        .map(|(id, ship, pages)| {
            format!("{{\"id\":\"{id}\",\"title\":\"T\",\"ship\":{ship},\"pages\":[{pages}]}}")
        })
        .collect();
    format!(
        "{{\"tasks\":[{}],\"generated\":[{generated}],\"reference_only\":[{refs}]}}",
        t.join(",")
    )
}

fn eight(first: &str, ship: bool) -> String {
    let mut t: Vec<(&str, bool, &str)> = TASKS.iter().map(|id| (*id, false, "")).collect();
    t[0] = ("install", ship, first);
    file(&t, "", "\"roadmap/\"")
}

fn pages() -> Vec<String> {
    ["install/README.md", "install/disk.md", "install/x/a.md", "roadmap/r.md"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn ships(p: &str) -> bool {
    p.starts_with("install/")
}

fn run(src: &str) -> Result<Vec<String>, String> {
    let nav = read(src)?;
    let out = resolve(&nav, &pages(), &ships)?;
    Ok(out[0].pages.clone())
}

#[test]
fn a_directory_takes_its_pages_readme_first() {
    let got = run(&eight("\"install/\"", true)).unwrap();
    assert_eq!(got, ["install/README.md", "install/disk.md", "install/x/a.md"]);
}

#[test]
fn a_page_entry_comes_before_its_directory() {
    let got = run(&eight("\"install/disk.md\",\"install/\"", true)).unwrap();
    assert_eq!(got, ["install/disk.md", "install/README.md", "install/x/a.md"]);
}

#[test]
fn every_refusal_names_its_cause() {
    let cases = [
        (eight("\"install/\",\"install/\"", true), "given twice"),
        (eight("\"install/gone.md\",\"install/\"", true), "names no page"),
        (eight("\"install/README.md\"", true), "in no task"),
        (eight("\"install/\"", false), "against the manifest"),
    ];
    for (src, why) in cases {
        let e = run(&src).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
}

#[test]
fn a_page_in_reference_only_ships_in_no_task() {
    let mut t: Vec<(&str, bool, &str)> = TASKS.iter().map(|id| (*id, false, "")).collect();
    t[0] = ("install", true, "\"install/\"");
    let e = run(&file(&t, "\"roadmap/r.md\"", "\"roadmap/\"")).unwrap_err();
    assert!(e.contains("generated `roadmap/r.md` is in no task"), "{e}");
}

#[test]
fn the_reader_takes_the_shape_only() {
    let mut t: Vec<(&str, bool, &str)> = TASKS.iter().map(|id| (*id, false, "")).collect();
    t.swap(0, 1);
    assert!(read(&file(&t, "", "")).unwrap_err().contains("not [\"install\""));
    let extra = eight("", false).replacen("\"generated\"", "\"extra\":[],\"generated\"", 1);
    assert!(read(&extra).unwrap_err().contains("has keys"));
    let title = eight("", false).replacen("\"title\":\"T\"", "\"title\":1", 1);
    assert!(read(&title).is_err());
    assert!(read(&eight("\"../x.md\"", false)).unwrap_err().contains("not a docs/ path"));
    assert!(read("{\"tasks\":[],\"tasks\":[]}").unwrap_err().contains("given twice"));
}

#[test]
fn a_title_is_the_first_line_as_an_h1() {
    assert_eq!(title_of("\n# The kernel\n\ntext"), Some("The kernel"));
    assert_eq!(title_of("## A fragment\n"), None);
    assert_eq!(title_of("text\n# Late\n"), None);
    assert_eq!(title_of("#\n"), None);
}
