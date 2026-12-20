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

//! The tool on folders written to the host disk: a template app passes with
//! the recipe the build records, and what a build leaves in out/ and
//! target/ changes nothing; a folder the machine would refuse gets the line
//! the Terminal prints, and the binary exits 0 or 1 by it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nonos_dev::{scaffold, Language, Recipe};
use nonos_dev_check::check_dir;

/// A fresh folder `name` holding `language`'s template, under a directory
/// of this test alone.
fn app(test: &str, name: &str, language: Language) -> PathBuf {
    let root = std::env::temp_dir().join(format!("nonos-dev-check-{}-{test}", std::process::id()));
    let dir = root.join(name);
    let _ = fs::remove_dir_all(&root);
    for (path, text) in scaffold(name, language).unwrap() {
        let at = dir.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }
    dir
}

fn run(dir: &Path) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_nonos-dev-check")).arg(dir).output().unwrap();
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn a_template_app_passes_and_what_a_build_leaves_is_not_read() {
    let dir = app("pass", "hello", Language::Rust);
    let first = check_dir(&dir).unwrap();
    assert_eq!(first.recipe, Recipe::for_language(Language::Rust, "hello").digest().unwrap());
    for left in ["out/hello", "target/release/hello", "target/x"] {
        fs::create_dir_all(dir.join(left).parent().unwrap()).unwrap();
        fs::write(dir.join(left), b"built").unwrap();
    }
    let again = check_dir(&dir).unwrap();
    assert_eq!((again.tree, again.archive.len()), (first.tree, first.archive.len()));
    let (code, said) = run(&dir);
    assert_eq!(code, 0);
    assert!(said.starts_with("hello: builds here as a rust app\nrecipe "), "{said}");
}

#[test]
fn a_folder_the_machine_refuses_gets_the_terminal_line() {
    let dir = app("c", "hi-c", Language::C);
    let (code, said) = run(&dir);
    assert_eq!(code, 1);
    assert_eq!(said, "nonos dev build: a c app is not built on this machine yet; a rust one is\n");
    let dir = app("none", "bare", Language::Rust);
    fs::remove_file(dir.join("app.manifest")).unwrap();
    assert_eq!(check_dir(&dir).err().unwrap(), "nonos dev build: bare/app.manifest cannot be read");
}
