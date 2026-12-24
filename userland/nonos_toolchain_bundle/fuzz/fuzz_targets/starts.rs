// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as a release table of toolchain starts: the parser never
//! panics, and a table it takes holds no more than the most rows, names in
//! strictly rising order, each image on a page, not empty, at most 256 MiB
//! and with an end that does not wrap, and is written back byte for byte.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_toolchain_bundle::{
    parse_starts, write_starts, MAX_STARTS, START_ALIGN, START_IMAGE_MAX,
};

fuzz_target!(|data: &[u8]| {
    let Ok(rows) = parse_starts(data) else { return };
    assert!(rows.len() <= MAX_STARTS);
    assert!(rows.windows(2).all(|w| w[0].program.as_str() < w[1].program.as_str()));
    for r in &rows {
        assert!(r.offset % START_ALIGN == 0, "{} off the page", r.program.as_str());
        assert!(r.len > 0 && r.len <= START_IMAGE_MAX, "{} length", r.program.as_str());
        assert!(r.offset.checked_add(r.len).is_some(), "{} wraps", r.program.as_str());
    }
    assert_eq!(write_starts(&rows).as_deref(), Ok(data), "read, then written back");
});
