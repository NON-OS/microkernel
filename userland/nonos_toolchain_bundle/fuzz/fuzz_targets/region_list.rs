// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as the records file and the region list of a tools partition:
//! a records file taken is its records written back byte for byte, names in
//! order and no more than the most; a list taken places each bundle on the
//! boundary, past the list, inside the partition, after the one before it
//! and named once among the records; and the list the writer lays out for
//! the records reads back as the bundles it placed.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_toolchain_bundle::{
    bundle_len, lay_out, parse_list, parse_records, records_file, Placed, Record, ALIGN, LIST_LEN,
    MAX_BUNDLES, RECORD_LEN,
};

/// The bundles of a list taken hold to the layout of the region.
fn placed_hold(placed: &[Placed], partition_len: u64, records: &[Record]) {
    assert!(placed.len() <= MAX_BUNDLES);
    let mut end_before = LIST_LEN as u64;
    for (i, p) in placed.iter().enumerate() {
        assert!(p.start % ALIGN == 0 && p.start >= end_before, "bundle {i} at {}", p.start);
        let end = p.start.checked_add(bundle_len(&p.record).expect("sized")).expect("no wrap");
        assert!(end <= partition_len, "bundle {i} ends past the partition");
        assert!(records.contains(&p.record), "bundle {i} has no record");
        assert!(placed[..i].iter().all(|q| q.record.name != p.record.name), "named twice");
        end_before = end;
    }
}

fuzz_target!(|data: &[u8]| {
    // A count of records, their bytes, the length of the partition, then the list.
    let Some((&n, rest)) = data.split_first() else { return };
    let cut = (usize::from(n % 4) * RECORD_LEN).min(rest.len());
    let (file, rest) = rest.split_at(cut);
    let Ok(records) = parse_records(file) else { return };
    assert!(records.len() <= MAX_BUNDLES);
    assert!(records.windows(2).all(|w| w[0].name.as_str() < w[1].name.as_str()));
    assert_eq!(records_file(&records).as_deref(), Ok(file), "read, then written back");
    if let Ok((list, placed, len)) = lay_out(&records) {
        assert_eq!(list.len(), LIST_LEN);
        assert_eq!(placed.len(), records.len(), "a bundle the writer left out");
        placed_hold(&placed, len, &records);
        assert_eq!(parse_list(&list, len, &records).as_ref(), Ok(&placed), "laid out, read back");
    }
    let (len, list) = rest.split_at(rest.len().min(8));
    let mut w = [0u8; 8];
    w[..len.len()].copy_from_slice(len);
    let partition_len = u64::from_le_bytes(w);
    let mut list = list.to_vec();
    list.resize(list.len().max(LIST_LEN), 0);
    if let Ok(placed) = parse_list(&list, partition_len, &records) {
        placed_hold(&placed, partition_len, &records);
    }
});
