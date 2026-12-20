// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What `nonos dev new` writes, held on the host: every file of a template
//! folder but its README goes into the app, NAME replaces every
//! placeholder, the manifest written names the app and its language, and a
//! name the manifest refuses yields no file at all, however it is spelled.

use std::collections::BTreeSet;
use std::path::Path;

use nonos_dev::{parse, scaffold, template, Language, Why, PLACEHOLDER};

const ALL: [Language; 4] = [Language::Rust, Language::C, Language::Go, Language::Python];

/// The files of a template folder, by the path the app gets: the tree keeps
/// `.cargo/config.toml` as `cargo-config.toml`, which a checkout ignores.
fn on_disk(dir: &Path, at: &str, out: &mut BTreeSet<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let name = e.file_name().into_string().unwrap();
        let rel = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
        if e.file_type().unwrap().is_dir() {
            on_disk(&e.path(), &rel, out);
        } else if rel == "cargo-config.toml" {
            out.insert(String::from(".cargo/config.toml"));
        } else if rel != "README.md" {
            out.insert(rel);
        }
    }
}

#[test]
fn each_template_carries_every_file_of_its_folder() {
    for lang in ALL {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates").join(lang.word());
        let mut want = BTreeSet::new();
        on_disk(&dir, "", &mut want);
        let got: BTreeSet<String> = template(lang).iter().map(|(p, _)| String::from(*p)).collect();
        assert_eq!(got, want, "{}", lang.word());
    }
}

#[test]
fn a_new_app_has_its_name_in_every_place_and_no_placeholder() {
    for lang in ALL {
        let files = scaffold("hello-2", lang).unwrap();
        assert_eq!(files.len(), template(lang).len());
        for (path, text) in &files {
            assert!(!text.contains(PLACEHOLDER), "{} {path}", lang.word());
        }
        let manifest = &files.iter().find(|(p, _)| *p == "app.manifest").unwrap().1;
        let m = parse(manifest.as_bytes()).unwrap();
        assert_eq!((m.name.as_str(), m.language), ("hello-2", lang));
    }
}

#[test]
fn a_name_the_manifest_refuses_yields_nothing() {
    let longest = "a".repeat(nonos_dev::NAME_MAX);
    assert!(scaffold(&longest, Language::Rust).is_ok());
    let too_long = "a".repeat(nonos_dev::NAME_MAX + 1);
    let carried = "x\nneeds: run, start programs";
    for name in ["", "Hello", "a b", "a/b", "../up", too_long.as_str(), carried, "x\nname: y"] {
        for lang in ALL {
            let why = scaffold(name, lang).unwrap_err().why;
            assert!(matches!(why, Why::BadName | Why::Twice | Why::Missing), "{name:?} {why:?}");
        }
    }
}

/*
 * A comment line is a manifest line the parser passes over, so a name that
 * carries one reads as the name before it; only the name read back keeps
 * the comment out of Cargo.toml and the program.
 */
#[test]
fn a_name_carrying_a_comment_line_yields_nothing() {
    for lang in ALL {
        let why = scaffold("x\n# then anything", lang).unwrap_err().why;
        assert_eq!(why, Why::BadName, "{}", lang.word());
    }
}
