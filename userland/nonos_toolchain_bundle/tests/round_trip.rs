// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bundle written and read back: every field, the payload boundary, the
//! lookup by path, and the order the writer imposes.

use nonos_toolchain_bundle::{table_len, write, Index, Item, Kind, Mode, Record, ALIGN};

const LLVM: [u8; 32] = [9; 32];

fn item<'a>(path: &'a str, kind: Kind, mode: Mode, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind, mode, bytes, root: [0; 32] }
}

fn sample() -> (Vec<u8>, Record) {
    let items = [
        item("bin/rustc", Kind::File, Mode::Program, b"\x7fELF program"),
        item("bin", Kind::Directory, Mode::Directory, &[]),
        Item { root: LLVM, ..item("llvm", Kind::Part, Mode::Directory, &[]) },
        item("lib", Kind::Directory, Mode::Directory, &[]),
        item("lib/empty", Kind::File, Mode::Data, b""),
        item("lib/libstd.rlib", Kind::File, Mode::Data, &[7u8; 5000]),
    ];
    write("rust", &items).expect("write")
}

fn index<'a>(bundle: &'a [u8], record: &Record) -> Index<'a> {
    Index::parse(bundle, record.body_len).expect("parse")
}

#[test]
fn every_field_read_back() {
    let (bundle, record) = sample();
    let index = index(&bundle, &record);
    assert_eq!(index.name().as_str(), "rust");
    assert_eq!((index.len(), record.name.as_str()), (6, "rust"));
    let rustc = index.find("bin/rustc").expect("rustc");
    assert_eq!((rustc.kind, rustc.mode, rustc.len), (Kind::File, Mode::Program, 12));
    let at = usize::try_from(rustc.offset).expect("offset");
    assert_eq!(&bundle[at..at + 12], b"\x7fELF program");
    let std = index.find("lib/libstd.rlib").expect("std");
    let at = usize::try_from(std.offset).expect("offset");
    assert!(bundle[at..at + 5000].iter().all(|&b| b == 7));
    let llvm = index.find("llvm").expect("llvm");
    assert_eq!((llvm.kind, llvm.root), (Kind::Part, LLVM));
    assert_eq!(index.find("bin").map(|e| (e.mode, e.root)), Some((Mode::Directory, [0; 32])));
    assert_eq!(index.find("lib/empty").map(|e| e.len), Some(0));
}

#[test]
fn table_sorted_and_payloads_on_the_boundary() {
    let (bundle, record) = sample();
    let index = index(&bundle, &record);
    let paths: Vec<&str> = (0..index.len()).filter_map(|i| index.get(i)).map(|e| e.path).collect();
    assert_eq!(paths, ["bin", "bin/rustc", "lib", "lib/empty", "lib/libstd.rlib", "llvm"]);
    let files = (0..index.len()).filter_map(|i| index.get(i)).filter(|e| e.kind == Kind::File);
    assert!(files.clone().all(|e| e.offset % ALIGN == 0));
    let spans: Vec<(u64, u64)> = files.map(|e| (e.offset, e.offset + e.len)).collect();
    assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0), "{spans:?}");
    assert_eq!(spans.last().map(|s| s.1), Some(record.body_len));
}

#[test]
fn table_len_read_from_the_header_alone() {
    let (bundle, record) = sample();
    assert_eq!(table_len(&bundle[..128]), Ok(128 + 6 * 320));
    assert_eq!(record.table_len, 128 + 6 * 320);
}

#[test]
fn names_not_in_the_table_are_not_found() {
    let (bundle, record) = sample();
    let index = index(&bundle, &record);
    for missing in ["", "bin/", "bin/rustcx", "a", "zzz", "lib/libstd"] {
        assert_eq!(index.find(missing), None, "{missing}");
    }
}

#[test]
fn path_past_the_field_is_refused_by_the_writer() {
    let long = "a".repeat(257);
    let refused = write("rust", &[item(&long, Kind::File, Mode::Data, b"x")]).map(|_| ());
    assert_eq!(refused, Err(nonos_toolchain_bundle::BundleError::Path(0)));
}

#[test]
fn empty_bundle_ends_at_its_table() {
    let (mut bundle, record) = write("rust", &[]).expect("write");
    assert_eq!((record.body_len, record.chunk_count()), (128, 1));
    bundle[24..32].copy_from_slice(&4096u64.to_le_bytes());
    let refused = Index::parse(&bundle, 4096).map(|_| ());
    assert_eq!(refused, Err(nonos_toolchain_bundle::BundleError::BodyLength(4096)));
}
