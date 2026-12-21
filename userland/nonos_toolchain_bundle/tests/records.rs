// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The 80-byte record and the records file the kernel bakes: each field
//! read back, and each one a bundle cannot have refused.

use nonos_toolchain_bundle::{parse_records, records_file, write, BundleError, Record, RECORD_LEN};

fn record(name: &str) -> Record {
    write(name, &[]).expect("write").1
}

#[test]
fn record_read_back_from_its_bytes() {
    let r = record("rust");
    assert_eq!(Record::from_bytes(&r.to_bytes()), Ok(r));
}

#[test]
fn record_fields_a_bundle_cannot_have_are_refused() {
    let r = record("rust");
    let with = |at: usize, value: u64| {
        let mut raw = r.to_bytes();
        raw[at..at + 8].copy_from_slice(&value.to_le_bytes());
        Record::from_bytes(&raw)
    };
    assert_eq!(with(72, 100), Err(BundleError::TableLength(100)), "shorter than a header");
    assert_eq!(with(72, 129), Err(BundleError::TableLength(129)), "not whole entries");
    assert_eq!(with(64, 127), Err(BundleError::BodyLength(127)), "body before the table ends");
    let huge = 262_144 * 65_536 + 1;
    assert_eq!(with(64, huge), Err(BundleError::BodyLength(huge)), "past the chunk bound");
    let mut raw = r.to_bytes();
    raw[0] = b'R';
    assert_eq!(Record::from_bytes(&raw), Err(BundleError::Name));
}

#[test]
fn records_file_sorted_by_name_and_read_back() {
    let file = records_file(&[record("rust"), record("llvm"), record("go")]).expect("file");
    let names: Vec<String> =
        parse_records(&file).expect("parse").iter().map(|r| r.name.as_str().to_owned()).collect();
    assert_eq!(names, ["go", "llvm", "rust"]);
}

#[test]
fn records_file_refusals() {
    assert_eq!(records_file(&[record("go"), record("go")]), Err(BundleError::Name));
    let many: Vec<Record> = (0..65).map(|i| record(&format!("t{i}"))).collect();
    assert_eq!(records_file(&many), Err(BundleError::Count(65)));
    let file = records_file(&[record("go"), record("rust")]).expect("file");
    assert_eq!(parse_records(&file[..=RECORD_LEN]), Err(BundleError::Short));
    let swapped = [&file[RECORD_LEN..], &file[..RECORD_LEN]].concat();
    assert_eq!(parse_records(&swapped), Err(BundleError::Order(1)));
    let twice = [&file[..RECORD_LEN], &file[..RECORD_LEN]].concat();
    assert_eq!(parse_records(&twice), Err(BundleError::Order(1)));
    let many = records_file(&many[..64]).expect("64 fit");
    let over = [&many[..], &file[RECORD_LEN..]].concat();
    assert_eq!(parse_records(&over), Err(BundleError::Count(65)));
}
