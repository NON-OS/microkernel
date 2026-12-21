// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bundle and its parts as one tree: directories merge; anything else
//! that meets, or a part not named with its root, refuses them all.

use nonos_toolchain_bundle::{meet, write, Given, Index, Item, Kind, MeetError, Mode, Record};

fn dir(path: &str) -> Item<'_> {
    Item { path, kind: Kind::Directory, mode: Mode::Directory, bytes: &[], root: [0; 32] }
}

fn file(path: &str) -> Item<'_> {
    Item { path, kind: Kind::File, mode: Mode::Data, bytes: b"x", root: [0; 32] }
}

fn part(path: &str, root: [u8; 32]) -> Item<'_> {
    Item { path, kind: Kind::Part, mode: Mode::Directory, bytes: &[], root }
}

fn bundle(name: &str, items: &[Item<'_>]) -> (Vec<u8>, Record) {
    write(name, items).expect("write")
}

fn index(b: &(Vec<u8>, Record)) -> Index<'_> {
    Index::parse(&b.0, b.1.body_len).expect("parse")
}

fn given(b: &(Vec<u8>, Record)) -> Given<'_> {
    Given { index: index(b), root: b.1.root }
}

#[test]
fn directories_of_both_merge_and_files_apart_are_kept() {
    let llvm = bundle("llvm", &[dir("bin"), file("bin/clang"), dir("llvm")]);
    let rust = bundle("rust", &[dir("bin"), file("bin/rustc"), part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Ok(()));
}

#[test]
fn file_meeting_a_file_refuses_the_part() {
    let llvm = bundle("llvm", &[file("ld")]);
    let rust = bundle("rust", &[file("ld"), part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Err(MeetError::Meet(0)));
}

#[test]
fn file_meeting_a_directory_refuses_the_part() {
    let llvm = bundle("llvm", &[dir("lib")]);
    let rust = bundle("rust", &[file("lib"), part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Err(MeetError::Meet(0)));
    let llvm = bundle("llvm", &[file("lib")]);
    let rust = bundle("rust", &[dir("lib"), part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Err(MeetError::Meet(0)));
}

#[test]
fn two_parts_meeting_each_other_refuse_the_later() {
    let a = bundle("a", &[file("x")]);
    let b = bundle("b", &[file("x")]);
    let top = bundle("top", &[part("a", a.1.root), part("b", b.1.root)]);
    assert_eq!(meet(&index(&top), &[given(&a), given(&b)]), Err(MeetError::Meet(1)));
}

#[test]
fn part_given_with_another_root_is_unnamed() {
    let llvm = bundle("llvm", &[file("ld")]);
    let rust = bundle("rust", &[part("llvm", [7; 32])]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Err(MeetError::Unnamed(0)));
}

#[test]
fn part_the_bundle_does_not_name_is_unnamed() {
    let gcc = bundle("gcc", &[file("ld")]);
    let rust = bundle("rust", &[part("llvm", gcc.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&gcc)]), Err(MeetError::Unnamed(0)));
}

#[test]
fn part_given_twice_is_unnamed() {
    let a = bundle("a", &[file("x")]);
    let top = bundle("top", &[part("a", a.1.root), part("b", [1; 32])]);
    assert_eq!(meet(&index(&top), &[given(&a), given(&a)]), Err(MeetError::Unnamed(1)));
}

#[test]
fn parts_missing_or_extra_are_refused_by_count() {
    let llvm = bundle("llvm", &[file("ld")]);
    let rust = bundle("rust", &[part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[]), Err(MeetError::Parts(1)));
    assert_eq!(meet(&index(&rust), &[given(&llvm), given(&llvm)]), Err(MeetError::Parts(1)));
}

#[test]
fn part_naming_a_part_is_refused() {
    let llvm = bundle("llvm", &[part("zlib", [3; 32])]);
    let rust = bundle("rust", &[part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Err(MeetError::Nested(0)));
}

#[test]
fn part_entry_is_no_path_of_the_tree() {
    let llvm = bundle("llvm", &[file("llvm")]);
    let rust = bundle("rust", &[part("llvm", llvm.1.root)]);
    assert_eq!(meet(&index(&rust), &[given(&llvm)]), Ok(()));
}
