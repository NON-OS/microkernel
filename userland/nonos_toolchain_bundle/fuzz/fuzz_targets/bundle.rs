// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as a bundle file: the parser never panics, and a file it
//! admits has a table that is sorted, finds each of its own paths, names
//! only bytes inside the body, no two files over one byte, and every chunk
//! of the body passes against the hashes the root was made over.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_toolchain_bundle::{Index, Kind, Record};

fuzz_target!(|bytes: &[u8]| {
    let Ok(record) = Record::of(bytes) else { return };
    let index = Index::parse(bytes, record.body_len).expect("an admitted file parses");
    let at = usize::try_from(record.hashes_at().expect("at")).expect("usize");
    assert_eq!(record.check_hashes(&bytes[at..]), Ok(()));
    let mut end_before = 0u64;
    let mut path_before: Option<&str> = None;
    for i in 0..index.len() {
        let e = index.get(i).expect("an admitted table decodes every entry");
        assert!(path_before.is_none_or(|p| p < e.path));
        assert_eq!(index.find(e.path), Some(e));
        if e.kind == Kind::File {
            let end = e.offset.checked_add(e.len).expect("admitted payloads do not wrap");
            assert!(e.offset >= end_before && end <= record.body_len);
            end_before = end;
        }
        path_before = Some(e.path);
    }
});
