// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A part: a name for a path, the root of the bundle it names, and never
//! the name of its own bundle.

use nonos_toolchain_bundle::{write, BundleError, Index, Item, Kind, Mode};

fn part(path: &str, root: [u8; 32]) -> Item<'_> {
    Item { path, kind: Kind::Part, mode: Mode::Directory, bytes: &[], root }
}

#[test]
fn part_with_its_root_is_admitted() {
    let (bundle, record) = write("rust", &[part("llvm", [1; 32])]).expect("write");
    let index = Index::parse(&bundle, record.body_len).expect("parse");
    assert_eq!(index.find("llvm").map(|e| e.root), Some([1; 32]));
}

#[test]
fn part_without_a_root_is_refused() {
    assert_eq!(write("rust", &[part("llvm", [0; 32])]).map(|_| ()), Err(BundleError::Part(0)));
}

#[test]
fn part_naming_its_own_bundle_is_refused() {
    assert_eq!(write("rust", &[part("rust", [1; 32])]).map(|_| ()), Err(BundleError::Part(0)));
}

#[test]
fn part_whose_path_is_no_name_is_refused() {
    let items = [
        Item { path: "a", kind: Kind::Directory, mode: Mode::Directory, bytes: &[], root: [0; 32] },
        part("a/b", [1; 32]),
        part("Llvm", [1; 32]),
    ];
    assert_eq!(write("rust", &items[..2]).map(|_| ()), Err(BundleError::Part(1)));
    assert_eq!(write("rust", &items[2..]).map(|_| ()), Err(BundleError::Part(0)));
}

#[test]
fn names_that_start_with_a_mark_are_refused() {
    for name in [".tc", "-tc", "_tc"] {
        assert_eq!(write(name, &[]).map(|_| ()), Err(BundleError::Name), "{name}");
    }
}
