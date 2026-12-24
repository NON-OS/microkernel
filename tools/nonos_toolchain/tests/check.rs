// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! An image read back the way its kernel and vfs read the tools partition:
//! served wherever the partition starts, and each fault named by the step
//! that would refuse it on a booted disk.

mod common;

use common::base_image;
use nonos_toolchain::{check, records, stick, PackError, Served};
use nonos_toolchain_bundle::{write, Item, Kind, Mode, Record, RegionError};

const SECTORS: u64 = 8195;

fn bundle(name: &str, fill: u8, size: usize) -> Vec<u8> {
    let bytes = vec![fill; size];
    let item = Item { path: "f", kind: Kind::File, mode: Mode::Data, bytes: &bytes, root: [0; 32] };
    write(name, &[item]).expect("write").0
}

/// A stick of `sectors` holding a rust bundle of four chunks and a small
/// go bundle, the records baked for them, and where its partition starts.
fn stick_of(name: &str, sectors: u64) -> (std::path::PathBuf, Vec<u8>, u64) {
    let (path, _) = base_image(name, sectors);
    let bundles = [bundle("rust", 1, 200_000), bundle("go", 2, 10)];
    let baked = records(&bundles).expect("records");
    let at = stick(&path, &baked, &bundles).expect("stick");
    (path, baked, at.first)
}

/// Byte `at` of the partition of the image flipped.
fn flip(path: &std::path::Path, first: u64, at: u64) {
    let mut img = std::fs::read(path).expect("read");
    img[usize::try_from(first * 512 + at).expect("at")] ^= 0x5a;
    std::fs::write(path, img).expect("write");
}

fn unserved(step: &'static str, at: u64) -> PackError {
    PackError::Unserved { name: "rust".to_owned(), step, at }
}

#[test]
fn every_bundle_is_served_wherever_the_partition_starts() {
    let (near, baked, first) = stick_of("near", SECTORS);
    let (far, again, moved) = stick_of("far", SECTORS * 3);
    assert_eq!(baked, again, "the same bundles");
    assert_ne!(first, moved, "the copy changes where the partition starts");
    let (a, b) = (check(&near, &baked).expect("near"), check(&far, &baked).expect("far"));
    assert_eq!((a.0, b.0), (first, moved));
    assert_eq!(a.2, b.2, "the list places each bundle from its partition, not the disk");
    let names: Vec<_> = a.2.iter().map(|s: &Served| (s.name.as_str(), s.chunks)).collect();
    assert_eq!(names, [("go", 1), ("rust", 4)]);
    assert!(a.2.iter().all(|s| s.entries == 1 && s.start % 4096 == 0));
    for (p, at) in [(&near, first), (&far, moved)] {
        let table = common::entries(&std::fs::read(p).expect("read"));
        assert!(table.iter().any(|e| e.1 == at), "the table names the partition served at {at}");
    }
    for p in [near, far] {
        std::fs::remove_file(p).expect("rm");
    }
}

#[test]
fn a_chunk_or_a_hash_changed_on_the_disk_is_named() {
    let (path, baked, first) = stick_of("chunk", SECTORS);
    let rust = check(&path, &baked).expect("whole").2.remove(1);
    flip(&path, first, rust.start + 65_536 + 7);
    assert_eq!(check(&path, &baked), Err(unserved("its chunk", 1)));
    flip(&path, first, rust.start + 65_536 + 7);
    let made = Record::of(&bundle("rust", 1, 200_000)).expect("record");
    let hashes = rust.start + made.hashes_at().expect("hashes") + 32;
    flip(&path, first, hashes);
    assert_eq!(check(&path, &baked), Err(unserved("its chunk hashes, against its root", 0)));
    std::fs::remove_file(path).expect("rm");
}

#[test]
fn records_of_another_bundle_of_the_same_name_fail_its_root() {
    let (path, _, _) = stick_of("root", SECTORS);
    let other = records(&[bundle("go", 2, 10), bundle("rust", 9, 200_000)]).expect("records");
    assert_eq!(check(&path, &other), Err(unserved("its chunk hashes, against its root", 0)));
    std::fs::remove_file(path).expect("rm");
}

#[test]
fn a_list_the_kernel_would_refuse_is_refused() {
    let (path, baked, first) = stick_of("list", SECTORS);
    let go = records(&[bundle("go", 2, 10)]).expect("records");
    assert_eq!(check(&path, &go), Err(PackError::Region(RegionError::Unknown(1))));
    flip(&path, first, 0);
    assert_eq!(check(&path, &baked), Err(PackError::Region(RegionError::Magic)));
    let (bare, _) = base_image("bare", SECTORS);
    assert_eq!(check(&bare, &baked), Err(PackError::Table("tools partitions", 0)));
    for p in [path, bare] {
        std::fs::remove_file(p).expect("rm");
    }
}
