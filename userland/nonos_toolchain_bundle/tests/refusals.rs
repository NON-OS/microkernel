// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Each rule of the layout broken in a bundle that is otherwise good, and
//! the refusal it gets: the whole bundle, never the entry alone.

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

#[test]
fn good_bundle_parses() {
    assert_eq!(parse(&good()), Ok(3));
}

#[test]
fn header_refusals() {
    use nonos_toolchain_bundle::MAX_ENTRIES;
    let mut b = good();
    put(&mut b, 0, b"NONOSTC2");
    assert_eq!(parse(&b), Err(BundleError::Magic));
    let mut b = good();
    put(&mut b, 8, &2u32.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Version(2)));
    let mut b = good();
    put(&mut b, 12, &(MAX_ENTRIES + 1).to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Count(MAX_ENTRIES + 1)));
    let mut b = good();
    put(&mut b, 16, &1u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::TableLength(1)));
    let mut b = good();
    put(&mut b, 24, &5u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::BodyLength(5)));
    let mut b = good();
    put(&mut b, 32, b"TC");
    assert_eq!(parse(&b), Err(BundleError::Name));
    let mut b = good();
    b[100] = 1;
    assert_eq!(parse(&b), Err(BundleError::Reserved(0)));
    assert_eq!(parse(&good()[..FIRST + ENTRY]), Err(BundleError::Short));
}

#[test]
fn path_refusals() {
    for bad in [&b"bin/.."[..], b"bin//", b"bin/.", b"/bin", b"bin/\x01"] {
        let mut b = good();
        put(&mut b, entry(1, 0), &[0u8; 8]);
        put(&mut b, entry(1, 0), bad);
        assert_eq!(parse(&b), Err(BundleError::Path(1)), "{bad:?}");
    }
    let mut b = good();
    b[entry(1, 200)] = b'x';
    assert_eq!(parse(&b), Err(BundleError::Path(1)));
}

#[test]
fn order_and_parent_refusals() {
    let mut b = good();
    put(&mut b, entry(2, 0), b"bin/a");
    assert_eq!(parse(&b), Err(BundleError::Order(2)));
    let mut b = good();
    put(&mut b, entry(0, 0), b"bim");
    assert_eq!(parse(&b), Err(BundleError::Parent(1)));
    let orphan = [item("lib/x", Kind::File, Mode::Data, b"x")];
    assert_eq!(write("tc", &orphan).map(|_| ()), Err(BundleError::Parent(0)));
}

#[test]
fn kind_and_mode_refusals() {
    let mut b = good();
    put(&mut b, entry(1, 260), &3u32.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Kind(1)));
    let mut b = good();
    put(&mut b, entry(1, 256), &0o777u32.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Kind(1)));
    let mut b = good();
    put(&mut b, entry(0, 272), &1u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Kind(0)));
    let mut b = good();
    put(&mut b, entry(1, 256), &0o40755u32.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Kind(1)));
    let mut b = good();
    put(&mut b, entry(0, 264), &4096u64.to_le_bytes());
    assert_eq!(parse(&b), Err(BundleError::Kind(0)), "a directory with an offset");
    let mut b = good();
    b[entry(1, 290)] = 1;
    assert_eq!(parse(&b), Err(BundleError::Kind(1)), "a root on a file");
    let mut b = good();
    b[entry(2, 315)] = 1;
    assert_eq!(parse(&b), Err(BundleError::Reserved(2)));
}
