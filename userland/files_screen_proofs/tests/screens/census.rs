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

//! The mount names every module the capsule declares, and no other: a file
//! added to the file manager and left out of the mount would otherwise go
//! unpainted here without a word.

use std::fs;

const FM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_file_manager/src/fm/mod.rs");
const MOUNT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/fm_mount");

fn names(text: &str, lead: &str) -> Vec<String> {
    let lines = text.lines().filter_map(|l| l.strip_prefix(lead)?.strip_suffix(';'));
    let mut out: Vec<String> = lines.map(String::from).collect();
    out.sort();
    out
}

#[test]
fn the_mount_names_each_module_of_the_file_manager_once() {
    let declared = names(&fs::read_to_string(FM).expect("fm/mod.rs"), "mod ");
    let mut mounted = Vec::new();
    for part in fs::read_dir(MOUNT).expect("the mount").flatten() {
        mounted.extend(names(&fs::read_to_string(part.path()).expect("a part"), "pub mod "));
    }
    mounted.sort();
    assert_eq!(mounted, declared, "src/fm_mount and capsule_file_manager/src/fm/mod.rs");
}
