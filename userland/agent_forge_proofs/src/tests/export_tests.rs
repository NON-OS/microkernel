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

//! A shipped Rust run laid out as a NONOS app: its code, a manifest
//! `nonos dev` reads that needs only `run`, Cargo files with no dependencies
//! and their lock; a run it cannot build offline, a bad name or a folder
//! already there is refused.

use std::fs;
use std::path::{Path, PathBuf};

use agent_forge::forge::export;

use crate::scratch::Scratch;

pub(super) const MAIN: &str = "fn main() {\n    println!(\"{}\", adder::add(2, 3));\n}\n";
pub(super) const CARGO: &str =
    "[package]\nname = \"adder-cli\"\nversion = \"0.2.0\"\n\n[dependencies]\n";

/// A shipped run in `s` whose tree holds `cargo` and `files`.
pub(super) fn shipped(s: &Scratch, cargo: &str, files: &[(&str, &str)]) -> PathBuf {
    let run = s.path().join("run");
    let tree = run.join("package/tree");
    let manifest = r#"{"package":"ab12","seal_root":"cd34","tree":"ef56"}"#;
    let at = [(run.join("package/MANIFEST.json"), manifest), (tree.join("Cargo.toml"), cargo)];
    for (at, text) in at.into_iter().chain(files.iter().map(|(p, t)| (tree.join(p), *t))) {
        fs::create_dir_all(at.parent().unwrap_or(Path::new("."))).unwrap_or_default();
        fs::write(at, text).unwrap_or_default();
    }
    run
}

pub(super) fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap_or_default()
}

#[test]
fn a_shipped_rust_run_is_laid_out_as_an_app_that_needs_only_run() {
    let s = Scratch::new("export");
    let run = shipped(
        &s,
        CARGO,
        &[("src/main.rs", MAIN), ("src/lib.rs", "pub fn add() {}\n"), ("src/deep/x.rs", "//\n")],
    );
    let app = s.path().join("apps/adder");
    let made = export(&run, &app, "adder").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(made.folder, app);
    assert!(
        made.description.contains("seal root cd34") && made.description.contains("package ab12")
    );
    assert_eq!(read(&app, "src/main.rs"), MAIN);
    assert_eq!(read(&app, "src/deep/x.rs"), "//\n");
    assert_eq!(read(&app, "app.manifest"), "name: adder\nlanguage: rust\nneeds: run\n");
    let m =
        nonos_dev::parse(read(&app, "app.manifest").as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((m.required, m.optional), (nonos_dev::bits_of("run").unwrap_or(0), 0));
    assert_eq!(read(&app, "Cargo.toml"), "[package]\nname = \"adder\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"adder_cli\"\n");
    assert_eq!(
        read(&app, "Cargo.lock"),
        "version = 3\n\n[[package]]\nname = \"adder\"\nversion = \"0.1.0\"\n"
    );
    assert!(read(&app, ".cargo/config.toml").contains("target = \"x86_64-nonos-user\""));
}
