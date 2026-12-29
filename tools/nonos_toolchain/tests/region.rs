// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A region and a records file built from packed bundles, read back the
//! way the kernel reads them.

use nonos_toolchain::{join, records, region, PackError};
use nonos_toolchain_bundle::{
    bundle_len, parse_list, parse_records, write, BundleError, Item, Kind, Mode, Record, LIST_LEN,
};

fn bundle(name: &str, size: usize) -> Vec<u8> {
    let bytes = vec![7u8; size];
    let item = Item { path: "f", kind: Kind::File, mode: Mode::Data, bytes: &bytes, root: [0; 32] };
    write(name, &[item]).expect("write").0
}

#[test]
fn region_holds_each_bundle_where_its_list_says() {
    let bundles = [bundle("rust", 90_000), bundle("go", 10)];
    let part = region(&bundles).expect("region");
    let baked = parse_records(&records(&bundles).expect("records")).expect("parse");
    let placed = parse_list(&part[..LIST_LEN], part.len() as u64, &baked).expect("list");
    assert_eq!(placed.iter().map(|p| p.record.name.as_str()).collect::<Vec<_>>(), ["go", "rust"]);
    for p in &placed {
        let start = usize::try_from(p.start).expect("start");
        let end = start + usize::try_from(bundle_len(&p.record).expect("len")).expect("end");
        assert_eq!(Record::of(&part[start..end]), Ok(p.record));
    }
    assert_eq!(part.len() % 4096, 0);
}

#[test]
fn file_that_is_not_a_bundle_builds_nothing() {
    let mut broken = bundle("go", 10);
    *broken.last_mut().expect("byte") ^= 1;
    let bundles = [bundle("rust", 10), broken];
    assert_eq!(region(&bundles), Err(PackError::Bundle(BundleError::Chunk(0))));
    assert_eq!(records(&bundles), Err(PackError::Bundle(BundleError::Chunk(0))));
}

#[test]
fn two_bundles_of_one_name_build_nothing() {
    let bundles = [bundle("go", 10), bundle("go", 20)];
    assert_eq!(records(&bundles), Err(PackError::Bundle(BundleError::Name)));
    assert!(matches!(region(&bundles), Err(PackError::Region(_))));
}

#[test]
fn records_files_made_apart_join_to_the_file_of_all_their_bundles() {
    let bundles = [bundle("r-test", 90_000), bundle("linux", 10), bundle("java-test", 20)];
    let packs = records(&[bundles[0].clone(), bundles[2].clone()]).expect("packs");
    let named = records(&bundles[1..2]).expect("named");
    assert_eq!(join(&[packs.clone(), named.clone()]), records(&bundles));
    assert_eq!(join(&[packs.clone(), Vec::new()]), Ok(packs.clone()));
    assert_eq!(join(&[packs.clone(), packs.clone()]), Err(PackError::Bundle(BundleError::Name)));
    assert_eq!(join(&[packs, named[1..].to_vec()]), Err(PackError::Bundle(BundleError::Short)));
}
