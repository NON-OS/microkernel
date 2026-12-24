// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::copy;
use crate::unit_walk::{MAX_BYTES, MAX_DEPTH, MAX_ENTRIES};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh directory for one test, removed when it drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Scratch {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("unit-copy-{}-{n}", std::process::id()));
        fs::create_dir_all(p.join("src")).unwrap();
        fs::create_dir_all(p.join("u/out")).unwrap();
        Scratch(p)
    }
    fn src(&self) -> PathBuf {
        self.0.join("src")
    }
    fn u(&self) -> PathBuf {
        self.0.join("u")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn put(root: &Path, rel: &str, bytes: &[u8]) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

fn refused(s: &Scratch, errno: &str) {
    let why = copy(&s.src(), &s.u()).unwrap_err();
    assert!(why.ends_with(&format!("({errno})")), "{why}");
    assert!(!s.u().join("pkg").exists(), "a refused copy wrote");
}

#[test]
fn the_sources_are_copied_with_their_bytes_and_no_nested_package() {
    let s = Scratch::new();
    put(&s.src(), "Cargo.toml", b"[package]\n");
    put(&s.src(), "build.rs", b"fn main() {}\n");
    put(&s.src(), "data/a/b.txt", b"b");
    put(&s.src(), "vendor/dep/Cargo.toml", b"[package]\n");
    put(&s.src(), "vendor/dep/src/lib.rs", b"");
    let pkg = copy(&s.src(), &s.u()).unwrap();
    assert_eq!(pkg, s.u().join("pkg"));
    assert_eq!(fs::read(pkg.join("build.rs")).unwrap(), b"fn main() {}\n");
    assert_eq!(fs::read(pkg.join("data/a/b.txt")).unwrap(), b"b");
    assert!(pkg.join("vendor").is_dir() && !pkg.join("vendor/dep").exists());
}

#[test]
fn a_link_in_the_sources_is_eloop_and_nothing_is_followed() {
    let s = Scratch::new();
    put(&s.src(), "a.txt", b"a");
    std::os::unix::fs::symlink("/etc", s.src().join("etc")).unwrap();
    refused(&s, "ELOOP");
}

/// Sources filled by `fill`, copied when `fits`, else refused E2BIG.
fn bound(fits: bool, fill: impl Fn(&Path)) {
    let s = Scratch::new();
    fill(&s.src());
    if fits {
        assert!(copy(&s.src(), &s.u()).is_ok())
    } else {
        refused(&s, "E2BIG")
    }
}

#[test]
fn the_bounds_hold_at_their_value_and_refuse_past_it() {
    let deep = |n: usize| move |src: &Path| put(src, &format!("{}f", "d/".repeat(n)), b"");
    bound(true, deep(MAX_DEPTH));
    bound(false, deep(MAX_DEPTH + 1));
    let many = |n: usize| move |src: &Path| (0..n).for_each(|i| put(src, &format!("f{i}"), b""));
    bound(true, many(MAX_ENTRIES));
    bound(false, many(MAX_ENTRIES + 1));
    let big = |extra: bool| {
        move |src: &Path| {
            fs::File::create(src.join("big")).unwrap().set_len(MAX_BYTES).unwrap();
            if extra {
                put(src, "one", b"1");
            }
        }
    };
    bound(true, big(false));
    bound(false, big(true));
}

#[test]
fn a_copy_already_there_is_eexist() {
    let s = Scratch::new();
    put(&s.src(), "a", b"a");
    fs::create_dir(s.u().join("pkg")).unwrap();
    assert!(copy(&s.src(), &s.u()).unwrap_err().contains("File exists"));
}

// The files of the walk swapped before the copy reads them.
#[path = "unit_copy_swap_tests.rs"]
mod swap;
