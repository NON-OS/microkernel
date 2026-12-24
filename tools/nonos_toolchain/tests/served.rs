// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A path is packed only when vfs can open it where it is served,
//! `/toolchains/<name>/<path>`: a vfs path request gives its length in one
//! byte, so 255 bytes at most, while the format holds 256 a path inside the
//! bundle. A part is served merged under the name of the bundle that names
//! it, so its paths are held to that name too.

use std::fs;
use std::path::PathBuf;

use nonos_toolchain::{pack, read, PackError, Part};
use nonos_toolchain_bundle::{write, Item, Kind, Mode};

/// `/toolchains/go/` before every path of the bundle `go`.
const ABOVE: usize = "/toolchains/go/".len();

/// A tree holding one file at `lib/<a...>`, its path `len` bytes long.
fn tree(test: &str, len: usize) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("nonos_toolchain-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("lib")).expect("mkdir");
    let path = format!("lib/{}", "a".repeat(len - 4));
    fs::write(dir.join(&path), b"x").expect("write");
    (dir, path)
}

#[test]
fn a_path_vfs_opens_at_255_bytes_is_packed() {
    let (dir, path) = tree("at", 255 - ABOVE);
    let packed = pack("go", &read(&dir).expect("read"), &[], u64::MAX).expect("pack");
    assert_eq!(packed.longest, path.len());
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn a_path_one_byte_past_is_refused_with_where_it_is_served() {
    let (dir, path) = tree("past", 256 - ABOVE);
    let refused = pack("go", &read(&dir).expect("read"), &[], u64::MAX).map(|_| ());
    let served = format!("/toolchains/go/{path}");
    assert_eq!(served.len(), 256);
    assert_eq!(refused, Err(PackError::Unpackable(served, "past the 255 bytes of a vfs path")));
    fs::remove_dir_all(dir).expect("clean");
}

#[test]
fn a_part_path_is_held_to_the_name_that_serves_it() {
    let path = format!("bin/{}", "b".repeat(255 - ABOVE - 4));
    let bin = Item {
        path: "bin",
        kind: Kind::Directory,
        mode: Mode::Directory,
        bytes: b"",
        root: [0; 32],
    };
    let file = Item { path: &path, kind: Kind::File, mode: Mode::Data, bytes: b"x", root: [0; 32] };
    let part = Part::of(write("ab", &[bin, file]).expect("write").0).expect("part");
    let (dir, _) = tree("part", 8);
    assert!(pack("go", &read(&dir).expect("read"), std::slice::from_ref(&part), u64::MAX).is_ok());
    let refused = pack("gox", &read(&dir).expect("read"), &[part], u64::MAX).map(|_| ());
    let served = format!("/toolchains/gox/{path}");
    assert_eq!(refused, Err(PackError::Unpackable(served, "past the 255 bytes of a vfs path")));
    fs::remove_dir_all(dir).expect("clean");
}
