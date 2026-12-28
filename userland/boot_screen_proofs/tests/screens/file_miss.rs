// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A file on no volume is said by the caller that needed it, never by the
//! search: the loader asks for optional files on every boot, and a missing
//! one is no ERROR on screen or serial.

use std::path::Path;

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");

fn read(rel: &str) -> String {
    std::fs::read_to_string(Path::new(SRC).join(rel)).expect("the loader source")
}

/// The body of `fn name` in `text`, up to the closing brace at its indent.
fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let end = text[at..].find("\n}\n").map_or(text.len(), |e| at + e + 3);
    &text[at..end]
}

#[test]
fn the_search_says_no_miss() {
    let load = read("loader/file/load.rs");
    let search = body(&load, "load_file_from_esp");
    assert!(search.contains("Err(FileLoadError::FileNotFound)"), "a miss is still FileNotFound");
    assert!(!search.contains("not found"), "the search said a miss:\n{search}");
}

#[test]
fn the_kernel_says_its_own_miss() {
    let load = read("loader/file/load.rs");
    assert!(body(&load, "load_kernel_binary")
        .contains("log_error(\"file\", \"Kernel not found at any expected path\")"));
}

#[test]
fn every_other_caller_takes_a_miss_for_absent() {
    // Each caller, and how its code goes on when the file is not there.
    let callers = [
        ("boot/crypto/rollback/approval_file.rs", "load_file_from_esp(st, path).ok()"),
        ("entry/approval.rs", "if let Ok(bytes) = load_file_from_esp("),
        ("entry/boot_evidence.rs", "load_file_from_esp(st, path).ok()"),
        (
            "entry/firmware_package.rs",
            "let Ok(bytes) = load_file_from_esp(st, path) else { return Module::default() };",
        ),
        ("entry/install_source.rs", ".map_or(Module::default(),"),
    ];
    for (file, absent) in callers {
        assert!(read(file).contains(absent), "{file} no longer takes a missing file for absent");
    }
    let mut found = Vec::new();
    walk(Path::new(SRC), &mut found);
    let mut named: Vec<&str> = callers.iter().map(|c| c.0).collect();
    named.push("loader/file/load.rs");
    named.sort();
    assert_eq!(
        found, named,
        "a new caller of load_file_from_esp must say whether a miss is an error"
    );
}

fn walk(dir: &Path, found: &mut Vec<&'static str>) {
    for entry in std::fs::read_dir(dir).expect("the loader source") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("a source file");
            if text
                .lines()
                .any(|l| l.contains("load_file_from_esp(") && !l.trim_start().starts_with("//"))
            {
                let rel = path
                    .strip_prefix(SRC)
                    .expect("under the source")
                    .to_string_lossy()
                    .into_owned();
                found.push(Box::leak(rel.into_boxed_str()));
            }
        }
    }
    found.sort();
}
