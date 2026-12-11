// NONOS Operating System (AGPL-3.0-or-later)
//! WOFF 1.0 tables that share one source range (NKA-2026-102): 64 entries
//! over one 4 MiB range, stored or deflated, are refused with the heap the
//! unwrap holds at once well under the few MiB of the font cap; and a real WOFF
//! still installs.

use super::woff2_tests::font;
use crate::browser::fonts::{family_key, ingest_font};
use crate::peak::peak_of;

const BODY: usize = (4 << 20) - 64 * 20 - 44 - 16;
const MIB: usize = 1 << 20;

/// A WOFF of 64 tables that all name the same \`len\` bytes at one offset.
fn woff(data: &[u8], comp: u32, orig: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(4 << 20);
    b.extend_from_slice(b"wOFF\0\x01\0\0");
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&64u16.to_be_bytes());
    b.resize(44, 0);
    let at = (44 + 64 * 20) as u32;
    for i in 0..64u32 {
        b.extend_from_slice(&i.to_be_bytes());
        b.extend_from_slice(&at.to_be_bytes());
        b.extend_from_slice(&comp.to_be_bytes());
        b.extend_from_slice(&orig.to_be_bytes());
        b.extend_from_slice(&[0; 4]);
    }
    b.extend_from_slice(data);
    b
}

fn refused_within(file: Vec<u8>, most: usize) {
    let key = family_key("overlapping woff proof");
    let mut installed = true;
    let peak = peak_of(|| installed = ingest_font(key, file));
    assert!(!installed);
    assert!(peak < most, "{} MiB held at once", peak / MIB);
}

#[test]
fn stored_tables_over_one_range_are_refused_without_copying_it() {
    let data = vec![7u8; BODY];
    refused_within(woff(&data, BODY as u32, 1), 4 * MIB);
}

#[test]
fn deflated_tables_over_one_range_are_refused_before_inflating() {
    let mut z = vec![0x78, 0x01];
    z.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    let data = vec![0u8; 64];
    let mut src = z.clone();
    src.extend_from_slice(&data);
    refused_within(woff(&src, src.len() as u32, 4 * MIB as u32), 4 * MIB);
}

#[test]
fn a_real_woff_still_installs() {
    assert!(ingest_font(family_key("geist woff proof"), font("GeistVariable.woff")));
}
