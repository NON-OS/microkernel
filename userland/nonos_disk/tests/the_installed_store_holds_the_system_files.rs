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

//! The system files the stick carries outside /linux/ and /capsules/: the
//! standard library of CPython under /usr/ and the signed shell under
//! /bin/ ("demo" and "dev" groups of tools/nix/store.json). An installed
//! disk whose store left them out had a cpython that found no encodings
//! module: its store was 107773440 bytes against the stick 116824576.

#[path = "common/fake_vfs.rs"]
mod fake_vfs;
#[path = "common/vfs/mod.rs"]
mod vfs;

extern crate alloc;

use std::collections::BTreeSet;

use fake_vfs::FakeVfs;
use nonos_disk::gather;

const STORE_JSON: &str = include_str!("../../../tools/nix/store.json");

/// The paths of store group `name` under `tree`.
fn group(name: &str, tree: &str) -> Vec<String> {
    let at = STORE_JSON.find(&format!("\"{name}\": [")).expect("the group");
    let body = &STORE_JSON[at..at + STORE_JSON[at..].find("\n ]").expect("its end")];
    body.split("\"path\": \"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .filter(|p| p.starts_with(tree))
        .collect()
}

fn system() -> Vec<String> {
    let mut paths = group("demo", "/usr/");
    paths.extend(group("dev", "/bin/"));
    paths
}

#[test]
fn the_library_of_cpython_and_the_shell_are_carried() {
    let paths = system();
    assert!(paths.iter().any(|p| p == "/usr/lib/python314.zip"), "{paths:?}");
    assert!(paths.iter().any(|p| p == "/bin/sh.elf"), "{paths:?}");
    let mut stick = FakeVfs::default();
    for p in &paths {
        // The zip at its size on the stick, 7580087 bytes; the rest small.
        let size = if p.ends_with(".zip") { 7_580_087 } else { 4096 };
        stick.put(p, &vec![0x5A; size]);
    }
    let c = gather(&mut stick);
    let names: BTreeSet<String> = vfs::load(c.store.bytes()).into_iter().map(|(n, _)| n).collect();
    let missing: Vec<&String> = paths.iter().filter(|p| !names.contains(*p)).collect();
    assert!(missing.is_empty(), "on the stick, not on the disk: {missing:?}");
    assert!(c.lost().is_none(), "{:?}", c.lost());
}

#[test]
fn a_file_the_stick_lists_and_will_not_give_fails_the_install() {
    let mut stick = FakeVfs::default();
    stick.put("/usr/lib/python3.14/os.py", b"os");
    stick.put("/usr/lib/python314.zip", b"zip");
    stick.unreadable.insert("/usr/lib/python314.zip".to_string());
    let c = gather(&mut stick);
    let said = c.lost().expect("the install says what it lost");
    assert!(said.contains("1 file"), "{said}");
}
