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
//! What a build sends and runs: every file but out/ and target/, and a
//! script that unpacks the sources from stdin, runs the recipe with its
//! messages on stderr and writes the program alone to stdout.

use nonos_dev::{is_source, no_toolchain, script, Language, Recipe, TARGET};

#[test]
fn sources_are_all_but_what_builds_leave() {
    for kept in [
        "Cargo.toml",
        "src/main.rs",
        ".cargo/config.toml",
        "app.manifest",
        "outline.txt",
        "src/out/x.rs",
    ] {
        assert!(is_source(kept), "{kept}");
    }
    for left in ["out/hello", "out", "target/release/hello", "target", ""] {
        assert!(!is_source(left), "{left}");
    }
}

#[test]
fn the_rust_run_unpacks_builds_and_writes_the_program() {
    let s = script(Language::Rust, "hello-2").unwrap();
    let recipe = Recipe::for_language(Language::Rust, "hello-2").argv.join(" ");
    let order = [
        "tar -xf -",
        "export PATH=/pkg/bin:$PATH",
        "LD_LIBRARY_PATH=/pkg/lib",
        &format!("{recipe} 1>&2"),
        &format!("cat target/{TARGET}/release/hello-2"),
    ];
    let at: Vec<usize> =
        order.iter().map(|p| s.find(p).unwrap_or_else(|| panic!("{p} in {s}"))).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{s}");
    assert!(s.starts_with("set -e;"));
}

#[test]
fn no_script_for_what_makes_no_program_here_or_a_name_the_shell_would_read() {
    for lang in [Language::C, Language::Go, Language::Python] {
        assert_eq!(script(lang, "hello"), None);
    }
    for name in ["", "a b", "a;rm", "$(x)", "A"] {
        assert_eq!(script(Language::Rust, name), None, "{name}");
    }
}

#[test]
fn with_no_packages_drive_the_run_says_what_is_missing_and_how_to_add_it() {
    let s = script(Language::Rust, "hello").unwrap();
    let line = no_toolchain("cargo");
    let check = s.find("[ -x /pkg/bin/cargo ] ||").expect("the toolchain is looked for");
    let said = s.find(&format!("echo '{line}' 1>&2; exit 127;")).expect("the line is said");
    let unpacked = s.find("tar -xf -").unwrap();
    assert!(check < said && said < unpacked, "before anything runs: {s}");
    assert!(!line.contains('\''), "the shell takes it whole");
    for words in ["cargo is not here", "packages drive", "/pkg", "--rust-drive", "build-an-app.md"]
    {
        assert!(line.contains(words), "{words}");
    }
}
