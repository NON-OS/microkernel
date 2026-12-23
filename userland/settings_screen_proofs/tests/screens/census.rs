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
//! added to Settings and left out of the mount would otherwise go
//! unpainted here without a word.

use std::fs;

const SETTINGS: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_settings/src/settings/mod.rs");
const MOUNT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/settings_mount/settings.rs");

fn names(text: &str, leads: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = text
        .lines()
        .filter_map(|l| leads.iter().find_map(|lead| l.strip_prefix(lead)?.strip_suffix(';')))
        .map(String::from)
        .collect();
    out.sort();
    out
}

#[test]
fn the_mount_names_each_module_of_settings_once() {
    let declared = names(
        &fs::read_to_string(SETTINGS).expect("settings/mod.rs"),
        &["mod ", "pub(crate) mod "],
    );
    let mounted = names(&fs::read_to_string(MOUNT).expect("the mount"), &["pub mod "]);
    assert_eq!(mounted, declared, "src/viewer_mount.rs and capsule_settings/src/settings/mod.rs");
}
