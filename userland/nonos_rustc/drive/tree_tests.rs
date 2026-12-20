// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::os::unix::fs::symlink;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tree-test-{name}-{}", std::process::id()));
    fs::create_dir_all(dir.join("a/b/c")).expect("a scratch tree");
    fs::write(dir.join("a/b/c/f"), b"f").expect("a file");
    fs::write(dir.join("a/g"), b"g").expect("a file");
    dir
}

#[test]
fn a_tree_goes_whole() {
    let dir = scratch("whole");
    assert_eq!(remove(&dir), Ok(()));
    assert!(!dir.exists());
}

#[test]
fn a_link_goes_and_what_it_names_stays() {
    let dir = scratch("link");
    let kept = scratch("kept");
    symlink(&kept, dir.join("a/to-kept")).expect("a link");
    assert_eq!(remove(&dir), Ok(()));
    assert!(kept.join("a/b/c/f").is_file());
    assert_eq!(remove(&kept), Ok(()));
}

#[test]
fn the_error_names_the_path_that_stayed() {
    let dir = scratch("stays");
    let file = dir.join("a/g");
    let why = remove(&file).expect_err("not a directory");
    assert!(why.starts_with(&format!("{}: list: ", file.display())), "{why}");
    assert!(file.is_file());
    assert_eq!(remove(&dir), Ok(()));
}

#[test]
fn a_directory_that_is_gone_fails_its_listing() {
    let dir = scratch("gone");
    assert_eq!(remove(&dir), Ok(()));
    let why = remove(&dir).expect_err("no directory");
    assert!(why.starts_with(&format!("{}: list: ", dir.display())), "{why}");
}
