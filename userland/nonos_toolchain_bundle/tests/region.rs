// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The region list: laid out and read back, and each rule a hostile list
//! breaks refused whole, with every length taken from the records.

use nonos_toolchain_bundle::{
    bundle_len, lay_out, parse_list, write, Item, Kind, Mode, Record, RegionError, LIST_LEN,
};

fn record(name: &str, bytes: &[u8]) -> Record {
    let item = Item { path: "f", kind: Kind::File, mode: Mode::Data, bytes, root: [0; 32] };
    write(name, &[item]).expect("write").1
}

fn records() -> Vec<Record> {
    vec![record("rust", &[1; 70_000]), record("go", &[2; 10]), record("llvm", &[3; 5000])]
}

fn put(list: &mut [u8], at: usize, bytes: &[u8]) {
    list[at..at + bytes.len()].copy_from_slice(bytes);
}

fn slot(i: usize, field: usize) -> usize {
    16 + i * 48 + field
}

#[test]
fn list_laid_out_and_read_back() {
    let records = records();
    let (list, placed, len) = lay_out(&records).expect("lay out");
    assert_eq!(parse_list(&list, len, &records), Ok(placed.clone()));
    let names: Vec<&str> = placed.iter().map(|p| p.record.name.as_str()).collect();
    assert_eq!(names, ["go", "llvm", "rust"]);
    assert_eq!(placed[0].start, LIST_LEN as u64);
    assert!(placed
        .windows(2)
        .all(|w| w[0].start + bundle_len(&w[0].record).expect("len") <= w[1].start));
    assert!(placed.iter().all(|p| p.start % 4096 == 0));
    let tail = placed.last().expect("last");
    assert_eq!(len, (tail.start + bundle_len(&tail.record).expect("len")).next_multiple_of(4096));
}

#[test]
fn header_of_the_list_refusals() {
    let records = records();
    let (good, _, len) = lay_out(&records).expect("lay out");
    let parse = |l: &[u8]| parse_list(l, len, &records).map(|_| ());
    let mut l = good.clone();
    put(&mut l, 0, b"NONOSTL2");
    assert_eq!(parse(&l), Err(RegionError::Magic));
    let mut l = good.clone();
    put(&mut l, 8, &2u32.to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Version(2)));
    let mut l = good.clone();
    put(&mut l, 12, &65u32.to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Count(65)));
    let mut l = good.clone();
    l[4000] = 1;
    assert_eq!(parse(&l), Err(RegionError::Reserved(3)));
    assert_eq!(parse(&good[..LIST_LEN - 1]), Err(RegionError::Short));
    assert_eq!(parse_list(&good, 4095, &records).map(|_| ()), Err(RegionError::Short));
}

#[test]
fn slot_refusals() {
    let records = records();
    let (good, placed, len) = lay_out(&records).expect("lay out");
    let parse = |l: &[u8]| parse_list(l, len, &records).map(|_| ());
    let mut l = good.clone();
    l[slot(1, 44)] = 1;
    assert_eq!(parse(&l), Err(RegionError::Reserved(1)));
    let mut l = good.clone();
    put(&mut l, slot(1, 0), b"java");
    assert_eq!(parse(&l), Err(RegionError::Unknown(1)));
    let mut l = good.clone();
    put(&mut l, slot(1, 0), &[0; 4]);
    assert_eq!(parse(&l), Err(RegionError::Reserved(1)), "an empty name");
    let mut l = good.clone();
    l.copy_within(slot(0, 0)..slot(0, 32), slot(2, 0));
    put(&mut l, slot(2, 0) + 2, &[0; 2]);
    assert_eq!(parse(&l), Err(RegionError::Repeat(2)));
    let mut l = good.clone();
    put(&mut l, slot(0, 32), &(placed[0].start + 1).to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Start(0)), "off the boundary");
    let mut l = good.clone();
    put(&mut l, slot(0, 32), &0u64.to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Start(0)), "inside the list");
    let mut l = good.clone();
    put(&mut l, slot(2, 32), &placed[1].start.to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Overlap(2)));
    assert_eq!(parse_list(&good, len - 4096, &records).map(|_| ()), Err(RegionError::Past(2)));
    let mut l = good;
    put(&mut l, slot(2, 32), &(u64::MAX - 4095).to_le_bytes());
    assert_eq!(parse(&l), Err(RegionError::Past(2)), "wraps");
}

#[test]
fn list_of_too_many_bundles_is_not_laid_out() {
    let many: Vec<Record> = (0..65).map(|i| record(&format!("t{i}"), b"x")).collect();
    assert_eq!(lay_out(&many).map(|_| ()), Err(RegionError::Count(65)));
}
