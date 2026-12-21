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

//! `--import` on folders written to the host disk: a copy of what a publish
//! wrote passes and names the key the Terminal named; one byte changed in
//! the program, or the listing of another app, is refused with the line
//! `nonos dev import` prints, and the binary exits 0 or 1 by it.

#[path = "../../../userland/nonos_dev_release_check/tests/support/mod.rs"]
pub mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nonos_dev::layout;
use nonos_dev_check::{check_import, key_id};
use nonos_dev_listing::{proposal_quoted, seal, Built};
use nonos_ed25519::{sign, KeyPair};
use nonos_hash::sha256;
use support::{app_with, hash, quoted::quoted_build, MANIFEST, PROGRAM, RECIPE};

/// The folder `name` holding what a publish of the template app wrote,
/// sealed by the key of `seed`, under a directory of this test alone.
fn published(test: &str, name: &str, seed: u8) -> PathBuf {
    let kp = KeyPair::from_seed([seed; 32]);
    let a = app_with(PROGRAM, |t| quoted_build(PROGRAM, RECIPE, sha256(t), kp.public));
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let built = Built {
        manifest: &m,
        manifest_bytes: MANIFEST,
        program: PROGRAM,
        recipe: RECIPE,
        tag: b"the start tag of the building machine",
        trailer: &a.trailer,
        root: a.root,
        publisher_name: "this machine",
        description: "a first app",
        receipt: &a.receipt,
    };
    let doc = proposal_quoted(&built, kp.public, hash(&a.receipt));
    let index = seal(&doc, kp.public, 1, 2, |b| sign(&kp, b).to_bytes()).unwrap();
    let root = std::env::temp_dir().join(format!("nonos-dev-import-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join(name);
    fs::create_dir_all(dir.join(layout::OUT)).unwrap();
    let n = "app-name";
    for (rel, bytes) in [
        (layout::listing(n), index.as_slice()),
        (layout::program(n), PROGRAM),
        (layout::trailer(n), &a.trailer),
        (layout::receipt(n), &a.receipt),
    ] {
        fs::write(dir.join(rel.replace(n, name)), bytes).unwrap();
    }
    dir
}

fn run(dir: &Path) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_nonos-dev-check")).arg("--import").arg(dir).output();
    let out = out.unwrap();
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn a_whole_copy_passes_under_the_key_the_terminal_named() {
    let dir = published("whole", "app-name", 5);
    let i = check_import(&dir).unwrap();
    assert_eq!(i.publisher, KeyPair::from_seed([5; 32]).public);
    let (code, said) = run(&dir);
    assert_eq!(code, 0);
    assert!(said.starts_with(&format!("imports under key {}...", key_id(&i.publisher))), "{said}");
}

#[test]
fn a_changed_byte_or_another_app_is_refused_with_the_import_line() {
    let dir = published("byte", "app-name", 6);
    let program = dir.join(layout::program("app-name"));
    let mut bytes = fs::read(&program).unwrap();
    bytes[4] ^= 1;
    fs::write(&program, bytes).unwrap();
    let (code, said) = run(&dir);
    assert_eq!(code, 1);
    assert!(said.starts_with("nonos dev import: The package is not the one the release names."));
    let other = published("other", "other-app", 7);
    let why = check_import(&other).err().unwrap();
    assert_eq!(why, nonos_dev_release_check::UNLISTED);
}
