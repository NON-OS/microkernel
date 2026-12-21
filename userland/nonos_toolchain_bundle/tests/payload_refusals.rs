// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Each payload rule broken in a bundle that is otherwise good: a payload
//! over another, off the boundary, past the body, wrapping, or in the
//! table.

use nonos_toolchain_bundle::{write, BundleError, Index, Item, Kind, Mode};

const ENTRY: usize = 320;
const FIRST: usize = 128;

fn item<'a>(path: &'a str, kind: Kind, mode: Mode, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind, mode, bytes, root: [0; 32] }
}

/// bin/, bin/a (8 bytes), bin/b (8 bytes): entries 0, 1 and 2.
fn good() -> Vec<u8> {
    let items = [
        item("bin", Kind::Directory, Mode::Directory, &[]),
        item("bin/a", Kind::File, Mode::Program, b"aaaaaaaa"),
        item("bin/b", Kind::File, Mode::Data, b"bbbbbbbb"),
    ];
    write("tc", &items).expect("write").0
}

/// The table read against the body length the good bundle has, so a
/// change to the header cannot move the length the reader holds.
fn parse(b: &[u8]) -> Result<u32, BundleError> {
    let body = u64::from_le_bytes(good()[24..32].try_into().expect("8"));
    Index::parse(b, body).map(|i| i.len())
}

fn put(b: &mut [u8], at: usize, bytes: &[u8]) {
    b[at..at + bytes.len()].copy_from_slice(bytes);
}

fn entry(i: usize, field: usize) -> usize {
    FIRST + i * ENTRY + field
}

fn off(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[entry(i, 264)..entry(i, 272)].try_into().expect("8"))
}

#[test]
fn payload_refusals() {
    let mut b = good();
    let first = off(&b, 1);
    put(&mut b, entry(2, 264), &first.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Payload(2)), "overlap");
    let mut b = good();
    let shifted = off(&b, 1) + 1;
    put(&mut b, entry(1, 264), &shifted.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Payload(1)), "boundary");
    let mut b = good();
    put(&mut b, entry(2, 272), &9u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Payload(2)), "past the body");
    let mut b = good();
    put(&mut b, entry(2, 272), &u64::MAX.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Payload(2)), "wraps");
    let mut b = good();
    put(&mut b, entry(1, 264), &0u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Payload(1)), "inside the table");
}

#[test]
fn body_that_ends_before_the_last_payload_is_refused() {
    let mut b = good();
    put(&mut b, entry(2, 272), &7u64.to_le_bytes());
    let body = u64::from_le_bytes(b[24..32].try_into().expect("8"));
    assert_eq!(parse(&b), Err(BundleError::BodyLength(body)));
}
