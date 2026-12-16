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

//! A capsule answers its callers on the reply name its Capsule.mk gives the
//! kernel. A constant in its source that names another sends every answer
//! to an inbox it does not own, and its callers time out instead of hearing
//! a refusal.

use std::fs;
use std::path::{Path, PathBuf};

use super::tests::field;

/// What this proof reads; tools/nix/inputs.py hands the build every match.
const SOURCES: &str = "userland/capsule_*/src";
const CONSTANT: &str = "KERNEL_REPLY_ENDPOINT: u64 = ";

fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        match p.is_dir() {
            true => rust_files(&p, into),
            false if p.extension().is_some_and(|x| x == "rs") => into.push(p),
            false => {}
        }
    }
}

/// The reply endpoint the capsule source names, as the kernel names it.
fn named_in_source(src: &Path) -> Option<String> {
    let mut files = Vec::new();
    rust_files(src, &mut files);
    files.iter().find_map(|f| {
        let text = fs::read_to_string(f).ok()?;
        let at = text.find(CONSTANT)?;
        let literal = text.get(at + CONSTANT.len()..)?.split(';').next()?;
        let hex = literal.trim().strip_prefix("0x")?.replace('_', "");
        Some(format!("endpoint.{}", u64::from_str_radix(&hex, 16).ok()?))
    })
}

#[test]
fn each_capsule_replies_on_the_name_its_capsule_mk_declares() {
    let userland = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut checked = 0;
    for dir in fs::read_dir(&userland).expect("userland").flatten() {
        let Ok(mk) = fs::read_to_string(dir.path().join("Capsule.mk")) else { continue };
        let Some(named) = named_in_source(&dir.path().join("src")) else { continue };
        let declared = field(&mk, "CAPSULE_REPLY_ENDPOINT").next().expect("a reply endpoint");
        let declared = declared.splitn(3, ':').nth(2).expect("kind:port:name").to_string();
        assert_eq!(named, declared, "{:?}", dir.file_name());
        checked += 1;
    }
    // An empty view fails as itself, never as a vacuous pass.
    assert!(checked >= 15, "{checked} capsules under {SOURCES} name a reply endpoint");
}
