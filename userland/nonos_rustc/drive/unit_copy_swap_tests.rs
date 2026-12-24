// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::super::{walked, write};
use super::{put, Scratch};
use std::fs;
use std::path::Path;

/// The refusal of a copy whose sources `swap` changed after the walk;
/// `rel` is the file the walk saw, never written.
fn swapped(rel: &str, swap: impl Fn(&Path, &Path)) -> String {
    let (s, out) = (Scratch::new(), Path::new("other/a"));
    put(&s.src(), rel, b"a");
    put(&s.0, &out.display().to_string(), b"secret");
    let src = s.src();
    let walk = walked(&src).unwrap();
    swap(&src, &s.0.join(out));
    let why = write(&walk, &s.u()).unwrap_err();
    assert!(!s.u().join("pkg").join(rel).exists());
    why
}

#[test]
fn a_file_swapped_after_the_walk_is_refused_before_a_byte_is_read() {
    let link = |src: &Path, to: &Path| {
        fs::remove_file(src.join("a")).unwrap();
        std::os::unix::fs::symlink(to, src.join("a")).unwrap();
    };
    assert!(swapped("a", link).ends_with("(ELOOP)"));
    let dir = |src: &Path, to: &Path| {
        fs::remove_dir_all(src.join("d")).unwrap();
        std::os::unix::fs::symlink(to.parent().unwrap(), src.join("d")).unwrap();
    };
    assert!(swapped("d/a", dir).ends_with("(EPERM)"));
}
