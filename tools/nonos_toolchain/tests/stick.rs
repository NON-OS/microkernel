// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools partition laid onto a stick image: the table a firmware
//! takes, the region where its entry says, read back the way the kernel
//! reads it, and the images the packer refuses to touch.

mod common;

use common::{base_image, entries, ESP_TYPE};
use nonos_toolchain::{records, stick, PackError, TOOLS_TYPE};
use nonos_toolchain_bundle::{
    bundle_len, parse_list, parse_records, write, Item, Kind, Mode, Record, LIST_LEN,
};

// A stick that ends off a MiB and off the 4096-byte boundary, the ESP from
// 1 MiB to the backup table, so the region has to be moved up to its start.
const SECTORS: u64 = 8195;

// The GUID of adr/0024 as a GPT stores it: the first three fields little
// endian, read here from its text, apart from the constant of the packer.
fn tools_type() -> Vec<u8> {
    let text = "d2f862a1-c9ef-4427-b765-b5abdb9e9002".replace('-', "");
    let b: Vec<u8> =
        (0..16).map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).expect("hex")).collect();
    [&b[..4], &b[4..6], &b[6..8]]
        .iter()
        .flat_map(|f| f.iter().rev())
        .chain(&b[8..])
        .copied()
        .collect()
}

fn bundle(name: &str, fill: u8, size: usize) -> Vec<u8> {
    let bytes = vec![fill; size];
    let item = Item { path: "f", kind: Kind::File, mode: Mode::Data, bytes: &bytes, root: [0; 32] };
    write(name, &[item]).expect("write").0
}

#[test]
fn image_with_the_region_and_without_both_hold_a_valid_table() {
    let (path, before) = base_image("valid", SECTORS);
    assert_eq!(entries(&before).len(), 1, "the stick of today: the ESP alone");
    let bundles = [bundle("rust", 1, 90_000), bundle("go", 2, 10)];
    let baked = records(&bundles).expect("records");
    let at = stick(&path, &baked, &bundles).expect("stick");
    let after = std::fs::read(&path).expect("read");
    let used = entries(&after);
    assert_eq!(used.len(), 2);
    assert_eq!(used[0], (ESP_TYPE, 2048, SECTORS - 34, String::new()), "the ESP entry kept");
    let tools = &used[1];
    assert_eq!(
        (tools.0, tools.1, tools.2, tools.3.as_str()),
        (TOOLS_TYPE, at.first, at.last, "NONOS-TOOLS")
    );
    assert_eq!(tools.0.to_vec(), tools_type(), "the type of adr/0024");
    assert_eq!(at.first * 512 % 4096, 0, "on the boundary");
    assert_eq!(at.first, 10240, "the first MiB past everything the stick held");
    let esp = 2048 * 512..usize::try_from(SECTORS - 33).expect("lba") * 512;
    assert_eq!(after[esp.clone()], before[esp], "the ESP untouched");
    assert_eq!(after.len() as u64, (at.last + 34) * 512, "grown by the region and its backup");
    std::fs::remove_file(path).expect("rm");
}

#[test]
fn list_in_the_image_names_bundles_whose_roots_are_the_records() {
    let (path, _) = base_image("list", SECTORS);
    let bundles = [bundle("rust", 1, 200_000), bundle("llvm", 3, 5000)];
    let baked = records(&bundles).expect("records");
    let at = stick(&path, &baked, &bundles).expect("stick");
    let img = std::fs::read(&path).expect("read");
    let part = &img[usize::try_from(at.first * 512).expect("start")..]
        [..usize::try_from((at.last - at.first + 1) * 512).expect("len")];
    let kernel = parse_records(&baked).expect("records file");
    let placed = parse_list(&part[..LIST_LEN], part.len() as u64, &kernel).expect("list");
    assert_eq!(placed.iter().map(|p| p.record.name.as_str()).collect::<Vec<_>>(), ["llvm", "rust"]);
    for p in &placed {
        let start = usize::try_from(p.start).expect("start");
        let len = usize::try_from(bundle_len(&p.record).expect("len")).expect("len");
        let read = Record::of(&part[start..start + len]).expect("bundle in place");
        assert_eq!(read.root, p.record.root, "{}", p.record.name.as_str());
    }
    std::fs::remove_file(path).expect("rm");
}

#[test]
fn records_that_differ_from_the_kernel_fail_and_leave_the_image() {
    let (path, before) = base_image("differ", SECTORS);
    let bundles = [bundle("rust", 1, 1000)];
    let other = records(&[bundle("rust", 9, 1000)]).expect("records");
    assert_eq!(stick(&path, &other, &bundles), Err(PackError::Records("rust".to_owned())));
    let empty = stick(&path, &[], &bundles);
    assert_eq!(empty, Err(PackError::Records("0 records against 1".to_owned())));
    let two = records(&[bundle("go", 1, 10), bundle("rust", 1, 1000)]).expect("records");
    assert_eq!(stick(&path, &two, &bundles), Err(PackError::Records("go".to_owned())));
    assert!(std::fs::read(&path).expect("read") == before, "the image untouched");
    std::fs::remove_file(path).expect("rm");
}

#[test]
fn table_that_is_not_whole_or_has_a_region_is_refused() {
    let bundles = [bundle("rust", 1, 1000)];
    let baked = records(&bundles).expect("records");
    let (path, _) = base_image("twice", SECTORS);
    stick(&path, &baked, &bundles).expect("first");
    let again = stick(&path, &baked, &bundles);
    assert_eq!(again, Err(PackError::Table("tools partition already at slot", 1)));
    let (broken, mut img) = base_image("broken", SECTORS);
    img[512 + 40] ^= 1;
    std::fs::write(&broken, &img).expect("write");
    assert_eq!(stick(&broken, &baked, &bundles), Err(PackError::Table("header at lba", 1)));
    for p in [path, broken] {
        std::fs::remove_file(p).expect("rm");
    }
}
