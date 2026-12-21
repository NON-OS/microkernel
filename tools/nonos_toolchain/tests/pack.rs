// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tree on the host packed and read back, and each tree or argument the
//! packer refuses.

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

use nonos_toolchain::{hex, pack, read, PackError, Part};
use nonos_toolchain_bundle::{write, BundleError, Index, Item, Kind, MeetError, Mode, Record};

/// A fresh directory for one test, named for it.
fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nonos_toolchain-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bin")).expect("mkdir");
    fs::create_dir_all(dir.join("lib/rustlib")).expect("mkdir");
    fs::write(dir.join("bin/rustc"), b"\x7fELF rustc").expect("write");
    fs::set_permissions(dir.join("bin/rustc"), fs::Permissions::from_mode(0o755)).expect("chmod");
    fs::write(dir.join("lib/rustlib/libstd.rlib"), vec![1u8; 9000]).expect("write");
    dir
}

/// The part `llvm` holding `path` as a file.
fn llvm(path: &str) -> Part {
    let item = Item { path, kind: Kind::File, mode: Mode::Data, bytes: b"x", root: [0; 32] };
    Part::of(write("llvm", &[item]).expect("write").0).expect("part")
}

#[test]
fn tree_packed_and_read_back() {
    let dir = scratch("round");
    let leaves = read(&dir).expect("read");
    let llvm = llvm("ld.lld");
    let root = llvm.record.root;
    let packed = pack("rust", &leaves, &[llvm], 1 << 20).expect("pack");
    assert_eq!(Record::of(&packed.file), Ok(packed.record));
    let index = Index::parse(&packed.file, packed.record.body_len).expect("parse");
    let rustc = index.find("bin/rustc").expect("rustc");
    assert_eq!((rustc.kind, rustc.mode, rustc.len), (Kind::File, Mode::Program, 10));
    assert_eq!(index.find("lib/rustlib/libstd.rlib").map(|e| e.mode), Some(Mode::Data));
    assert_eq!(index.find("llvm").map(|e| e.root), Some(root));
    assert_eq!((packed.entries, packed.longest), (6, "lib/rustlib/libstd.rlib".len()));
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn link_in_the_tree_is_refused() {
    let dir = scratch("link");
    symlink("rustc", dir.join("bin/cc")).expect("link");
    let refused = read(&dir).map(|_| ());
    assert!(matches!(refused, Err(PackError::Unpackable(ref p, "link")) if p.ends_with("bin/cc")));
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn bundle_past_its_budget_names_its_size_and_largest() {
    let dir = scratch("budget");
    let leaves = read(&dir).expect("read");
    let size = pack("rust", &leaves, &[], u64::MAX).expect("pack").file.len() as u64;
    assert!(pack("rust", &leaves, &[], size).is_ok(), "a bundle at its budget fits");
    let Err(PackError::OverBudget { size: got, budget, largest }) =
        pack("rust", &leaves, &[], size - 1)
    else {
        panic!("not refused");
    };
    assert_eq!((got, budget), (size, size - 1));
    assert_eq!(largest.first(), Some(&("lib/rustlib/libstd.rlib".to_owned(), 9000)));
    assert_eq!(largest.len(), 2, "files alone, not directories");
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn part_meeting_the_tree_is_refused() {
    let dir = scratch("meet");
    let leaves = read(&dir).expect("read");
    let refused = pack("rust", &leaves, &[llvm("lib")], u64::MAX).map(|_| ());
    assert!(matches!(refused, Err(PackError::Meet(MeetError::Meet(0)))));
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn part_file_that_is_no_bundle_is_refused() {
    let mut file = llvm("ld.lld").file;
    let last = file.len() - 1;
    file[last] ^= 1;
    assert!(matches!(Part::of(file), Err(PackError::Bundle(BundleError::Chunk(0)))));
    assert!(matches!(Part::of(b"NONOSTC1".to_vec()), Err(PackError::Bundle(_))));
}

#[test]
fn root_is_written_as_lowercase_hex() {
    assert_eq!(hex(&[0xab; 32]), "ab".repeat(32));
    assert_eq!(hex(&[0x0f; 32]), "0f".repeat(32));
}

#[test]
fn bad_bundle_name_is_refused() {
    let dir = scratch("name");
    let leaves = read(&dir).expect("read");
    assert!(matches!(pack("Rust", &leaves, &[], u64::MAX), Err(PackError::Bundle(_))));
    fs::remove_dir_all(dir).expect("clean");
}
