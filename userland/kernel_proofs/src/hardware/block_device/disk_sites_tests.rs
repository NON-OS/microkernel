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

//! Every place the block layer reads, sizes, writes, flushes or lends a
//! disk by its backend (src/hardware/block_device), each with why it cannot
//! touch a disk failed for the boot: it asks `selected()` or `usable()`
//! first, it runs only before a disk is kept, it reads a data drive, which
//! is never the NONOS disk, or it only shares the name and reads no disk.
//! A new site fails here until it is placed.

use std::collections::BTreeMap;

use crate::proofs_8::transport_takeover::text::{between, code};

const SITES: [&str; 8] = [
    "read_on(",
    "capacity_on(",
    "head(",
    ".disk.lent",
    ".disk.read)",
    ".disk.write)",
    ".disk.capacity)",
    ".disk.flush)",
];

/// (file, site, count, why it never reaches a failed disk).
const PLACED: &[(&str, &str, usize, &str)] = &[
    ("read.rs", "read_on(", 4, "selected(), usable(), the definition, and head() for identify"),
    ("read.rs", ".disk.read)", 1, "read_on itself"),
    ("read.rs", "head(", 1, "the definition, which reads by read_on"),
    ("lent.rs", ".disk.lent", 1, "after selected()"),
    ("verdict.rs", "head(", 1, "no disk: the head compare the verdict is handed"),
    ("wire/native.rs", "head(", 3, "no disk: the header of a wire request"),
    ("capacity.rs", "capacity_on(", 2, "selected() and the definition"),
    ("capacity.rs", ".disk.capacity)", 1, "capacity_on itself"),
    ("write.rs", ".disk.write)", 1, "after selected()"),
    ("flush.rs", ".disk.flush)", 1, "after selected()"),
    ("identify.rs", "capacity_on(", 1, "the walk, before any keep"),
    ("identify.rs", "head(", 2, "the walk, before any keep"),
    ("gpt/read.rs", "read_on(", 4, "the table read of identify, before any keep"),
    ("boot_keep.rs", "read_on(", 1, "the head compare of decide, before the keep"),
    ("data_drive/pass.rs", "read_on(", 1, "every disk but the kept one"),
    ("data_drive/pass.rs", "capacity_on(", 1, "a drive whose header verified"),
    ("data_drive/mod.rs", "read_on(", 2, "a data drive the pass offered"),
    ("data_drive/mod.rs", "head(", 1, "is_data_drive, from the walk before any keep"),
    ("data_drive/generation.rs", "read_on(", 1, "a data drive the pass offered"),
];

fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).expect("block_device") {
        let p = e.expect("entry").path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn every_disk_site_of_the_block_layer_is_placed() {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/hardware/block_device");
    let mut all = Vec::new();
    files(&root, &mut all);
    let mut found = BTreeMap::new();
    for p in all {
        let text = code(&std::fs::read_to_string(&p).expect("source"));
        let name = p.strip_prefix(&root).expect("under").to_string_lossy().replace('\\', "/");
        for site in SITES {
            let n = text.matches(&code(site)).count();
            if n > 0 {
                found.insert((name.clone(), site), n);
            }
        }
    }
    let placed: BTreeMap<_, _> =
        PLACED.iter().map(|&(f, s, n, _)| ((f.to_string(), s), n)).collect();
    assert_eq!(found, placed, "a disk site not placed, or one gone");
}

#[test]
fn the_data_drive_pass_skips_the_kept_disk() {
    let pass = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../src/hardware/block_device/data_drive/pass.rs"),
    )
    .expect("pass");
    let body = between(&pass, "pub(super) fn pass()", "let role = match");
    let skip = "let nonos = super::super::kept::chosen(); \
                let mut block = Box::new([0u8; HEADER_BYTES]); for b in by_serial() { \
                if Some(b) == nonos || read_on(b, 0, &mut block[..]).is_err() { continue; }";
    assert!(body.contains(&code(skip)), "{body}");
}
