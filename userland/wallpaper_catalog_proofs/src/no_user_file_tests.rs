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

//! The wallpaper shows on the lock screen, before anyone gave a passphrase,
//! so nothing of a person's own files may ever be in it: the service draws
//! the picture built into it and the pinned ones the catalog hands over,
//! holds no right to files, and names no service that reads them.

use std::path::Path;

use nonos_wallpapers::PINS;

use crate::catalog::{with_bytes, Fetch};

const MAKE: &str = include_str!("../../capsule_wallpaper/Capsule.mk");
/// The bit of FileSystem in a capability word (src/capabilities/types/defs.rs).
const FILE_SYSTEM: u64 = 1 << 6;

fn caps(name: &str) -> u64 {
    let line = MAKE.lines().find(|l| l.starts_with(name)).expect(name);
    let word = line.split(":= 0x").nth(1).expect("a hex word").trim();
    u64::from_str_radix(word, 16).unwrap()
}

fn sources(dir: &Path, found: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else {
            found.push(std::fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn the_service_holds_no_right_to_files() {
    let defs = include_str!("../../../src/capabilities/types/defs.rs");
    assert!(defs.contains("    FileSystem = 1 << 6,"));
    for word in ["CAPSULE_REQUIRED_CAPS", "CAPSULE_OPTIONAL_CAPS"] {
        assert_eq!(caps(word) & FILE_SYSTEM, 0, "{word}");
    }
}

#[test]
fn the_service_names_no_service_that_reads_files() {
    let mut all = Vec::new();
    sources(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_wallpaper/src")), &mut all);
    assert!(all.len() > 30, "the sources were read: {}", all.len());
    for said in ["vfs", "Vfs", "mk_open", "/nonos/", "/home/"] {
        assert!(all.iter().all(|s| !s.contains(said)), "{said}");
    }
}

#[test]
fn the_catalog_hands_over_pinned_pictures_and_no_other() {
    for index in [PINS.len() as u32, PINS.len() as u32 + 1, u32::MAX] {
        assert_eq!(with_bytes(index, |_| ()), Err(Fetch::Unknown));
    }
}
