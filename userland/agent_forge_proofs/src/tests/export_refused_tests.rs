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

//! What an export refuses: a folder already there, a tree that cannot build
//! offline on NONOS, a name nonos dev would refuse, a run with no package.

use std::fs;

use agent_forge::forge::export;

use super::export_tests::{read, shipped, CARGO, MAIN};
use crate::scratch::Scratch;

#[test]
fn a_folder_already_there_is_refused_and_left_as_it_was() {
    let s = Scratch::new("export");
    let run = shipped(&s, CARGO, &[("src/main.rs", MAIN)]);
    let app = s.path().join("adder");
    fs::create_dir_all(&app).unwrap_or_default();
    fs::write(app.join("mine"), "kept").unwrap_or_default();
    assert!(export(&run, &app, "adder").is_err());
    assert_eq!(read(&app, "mine"), "kept");
    assert!(!app.join("app.manifest").exists());
}

#[test]
fn a_tree_that_cannot_build_offline_on_nonos_is_refused() {
    let named = "[package]\nname = \"a\"\n";
    for (cargo, main) in [
        (format!("{named}[dependencies]\nserde = \"1\"\n"), true),
        (format!("{named}[dev-dependencies]\n\n  rand = \"0.8\"\n"), true),
        (format!("{named}[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n"), true),
        (String::new(), true),
        (named.to_string(), false),
    ] {
        let s = Scratch::new("export");
        let files: &[(&str, &str)] =
            if main { &[("src/main.rs", MAIN)] } else { &[("src/lib.rs", "")] };
        let run = shipped(&s, &cargo, files);
        assert!(export(&run, &s.path().join("app"), "app").is_err(), "{cargo}");
        assert!(!s.path().join("app").exists(), "{cargo}");
    }
}

#[test]
fn dependency_tables_with_only_comments_and_blanks_build_offline() {
    let s = Scratch::new("export");
    let cargo =
        "[package]\nname = \"a\"\n\n[dependencies]\n# none\n\n[profile.release]\nlto = true\n";
    let run = shipped(&s, cargo, &[("src/main.rs", MAIN)]);
    let app = s.path().join("app");
    assert!(export(&run, &app, "app").is_ok());
    assert!(!read(&app, "Cargo.toml").contains("[lib]"));
}

#[test]
fn an_app_name_nonos_dev_would_refuse_is_refused() {
    let long = "a".repeat(33);
    for name in ["", "Adder", "add_er", "add er", long.as_str()] {
        let s = Scratch::new("export");
        let run = shipped(&s, CARGO, &[("src/main.rs", MAIN)]);
        assert!(export(&run, &s.path().join("app"), name).is_err(), "{name}");
    }
    let s = Scratch::new("export");
    let run = shipped(&s, CARGO, &[("src/main.rs", MAIN)]);
    assert!(export(&run, &s.path().join("app"), &format!("{}ab", "a-9".repeat(10))).is_ok());
}

#[test]
fn a_run_that_shipped_no_package_is_refused() {
    let s = Scratch::new("export");
    let run = shipped(&s, CARGO, &[("src/main.rs", MAIN)]);
    fs::remove_file(run.join("package/MANIFEST.json")).unwrap_or_default();
    assert!(export(&run, &s.path().join("app"), "app").is_err());
}
