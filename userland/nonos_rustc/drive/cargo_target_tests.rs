// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{make, pin, place, Target};
use std::path::Path;

#[test]
fn a_build_goes_below_the_child_tree_of_its_run() {
    let t = place(Path::new("/r/b.1/tool"), "rg").unwrap();
    assert_eq!(t, Target { run: "/r/b.1".into(), dir: "/r/b.1/child/cargo/rg".into() });
    assert_eq!(pin(&t.dir), "build.build-dir='/r/b.1/child/cargo/rg'");
}

#[test]
fn a_bad_name_or_work_directory_is_eperm() {
    for name in ["", "Rg", "r-g", "1", "../x", "r/g"] {
        assert!(place(Path::new("/r/tool"), name).unwrap_err().ends_with("(EPERM)"), "{name}");
    }
    for work in [
        "/tool",
        "tool",
        "/r/b.1/x",
        "/r/../tool",
        "/r/./tool",
        "/r//tool",
        "/r{x}/tool",
        "/r'/tool",
        "/r x/tool",
    ] {
        assert!(place(Path::new(work), "rg").unwrap_err().ends_with("(EPERM)"), "{work}");
    }
}

#[test]
fn a_second_build_of_the_same_name_is_eexist() {
    let base = std::env::temp_dir().join(format!("cargo-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let t = place(&base.join("tool"), "rg").unwrap();
    make(&t).unwrap();
    assert!(t.dir.is_dir());
    assert!(make(&t).unwrap_err().contains("File exists"));
    make(&place(&base.join("tool"), "links").unwrap()).unwrap();
    std::fs::remove_dir_all(base).unwrap();
}
