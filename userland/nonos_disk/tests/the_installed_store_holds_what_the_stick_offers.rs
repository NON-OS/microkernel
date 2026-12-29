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

//! What the stick offers under /linux/, as the image lays it (the "linux"
//! group of tools/nix/store.json), against what an install carries into the
//! new disk's store: each file lands there, or the screen says what did
//! not: a full store leaves a program out whole, never the files a carried
//! program reads.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fake_vfs.rs"]
mod fake_vfs;
#[path = "common/files.rs"]
mod files;
#[path = "common/vfs/mod.rs"]
mod vfs;

extern crate alloc;

use std::collections::BTreeSet;

use fake_vfs::FakeVfs;
use nonos_disk::{describe, gather, Plan, MIN_DISK_SECTORS};
use nonos_disk_map::MAX_TOTAL_BYTES;

const STORE_JSON: &str = include_str!("../../../tools/nix/store.json");
const MIB: usize = 1 << 20;

/// Every path of the "linux" group, as the stick holds it.
fn offered() -> Vec<String> {
    let at = STORE_JSON.find("\"linux\": [").expect("a linux group");
    let group = &STORE_JSON[at..at + STORE_JSON[at..].find("\n ]").expect("its end")];
    let paths: Vec<String> = group
        .split("\"path\": \"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .collect();
    assert!(paths.len() > 100, "{} paths", paths.len());
    assert!(paths.iter().all(|p| p.starts_with("/linux/")));
    paths
}

/// The stick: each file of the group, the standard library at its size class.
fn stick() -> FakeVfs {
    let mut v = FakeVfs::default();
    for p in offered() {
        let size = if p.ends_with(".zip") { 12 * MIB } else { 4096 };
        v.put(&p, &vec![0x5A; size]);
    }
    v
}

fn carried_names(v: &mut FakeVfs) -> (nonos_disk::Carried, BTreeSet<String>) {
    let c = gather(v);
    let names = vfs::load(c.store.bytes()).into_iter().map(|(n, _)| n).collect();
    (c, names)
}

#[test]
fn the_installed_store_holds_every_file_the_stick_offers() {
    let (c, names) = carried_names(&mut stick());
    let offered: BTreeSet<String> = offered().into_iter().collect();
    let missing: Vec<&String> = offered.difference(&names).collect();
    assert!(missing.is_empty(), "offered on the stick, not on the disk: {missing:?}");
    assert!(names.contains("/linux/usr/lib/python312.zip"), "python3 has its standard library");
    assert_eq!((c.left_out, c.skipped, c.data_left_out), (0, 0, 0));
}

#[test]
fn a_store_too_small_for_all_of_it_keeps_every_file_and_names_the_program_left_out() {
    let mut v = stick();
    let big = "/linux/bin/qwenchat";
    v.put(big, &vec![0xE1; MAX_TOTAL_BYTES as usize - 5 * MIB]);
    for proof in [".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin"] {
        v.put(&format!("{big}{proof}"), b"p");
    }
    let (c, names) = carried_names(&mut v);
    let data: Vec<String> = offered()
        .into_iter()
        .filter(|p| !p.ends_with(".bin") && !offered().contains(&format!("{p}.zk_trailer.bin")))
        .collect();
    assert!(data.iter().all(|p| names.contains(p)), "every file the programs read is carried");
    assert_eq!(c.data_left_out, 0);
    assert!(c.left_out > 0, "a program the store has no room for is left out");
    let f = files::files();
    let image = files::image(&f);
    let plan = Plan::new(MIN_DISK_SECTORS, &image, c.store.clone(), entropy::ENTROPY).unwrap();
    let said: Vec<String> = describe(&plan, &c)
        .into_iter()
        .filter(|r| r.label == "left out")
        .map(|r| r.value)
        .collect();
    assert_eq!(said.len(), 1, "and the screen says so");
}

/// A guest wrote over a file the image laid under /linux/ and made a new
/// one beside it: neither is carried, the laid files are, and the screen
/// says how many stayed on the stick.
#[test]
fn a_file_the_session_wrote_under_linux_stays_on_the_stick() {
    let mut v = stick();
    let passwd = "/linux/etc/passwd";
    assert!(offered().iter().any(|p| p == passwd), "the image lays {passwd}");
    v.put(passwd, b"root::0:0::/root:/bin/sh\nguest::0:0::/:/bin/sh\n");
    v.changed.insert(passwd.to_string());
    v.put("/linux/etc/made-by-a-guest", b"x");
    v.changed.insert("/linux/etc/made-by-a-guest".to_string());
    let (c, names) = carried_names(&mut v);
    assert!(!names.contains(passwd), "a changed file is not carried");
    assert!(!names.contains("/linux/etc/made-by-a-guest"), "nor one the session made");
    assert!(names.contains("/linux/usr/lib/python312.zip"), "the laid files are");
    assert_eq!(c.data_changed, 2);
    let f = files::files();
    let image = files::image(&f);
    let plan = Plan::new(MIN_DISK_SECTORS, &image, c.store.clone(), entropy::ENTROPY).unwrap();
    let carried: Vec<String> =
        describe(&plan, &c).into_iter().filter(|r| r.label == "carried").map(|r| r.value).collect();
    assert_eq!(carried.len(), 1);
    assert!(carried[0].contains("2 files changed since the image left out"), "{carried:?}");
}
