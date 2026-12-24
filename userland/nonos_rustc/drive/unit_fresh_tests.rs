// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{fresh, STAMP};
use std::fs;
use std::path::PathBuf;

/// A unit directory holding an empty `out` and `extra`, removed when done.
fn unit(name: &str, extra: &[(&str, &[u8])]) -> PathBuf {
    let u = std::env::temp_dir().join(format!("unit-fresh-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&u);
    fs::create_dir_all(u.join("out")).unwrap();
    for (rel, body) in extra {
        fs::write(u.join(rel), body).unwrap();
    }
    u
}

#[test]
fn a_unit_holds_only_what_cargo_leaves_before_the_start() {
    for (name, extra) in [("bare", &[][..]), ("stamped", &[("invoked.timestamp", STAMP)][..])] {
        let u = unit(name, extra);
        assert!(fresh(&u).is_ok(), "{name}");
        fs::remove_dir_all(u).unwrap();
    }
    let forged = b"This file has an mtime of when this was startex";
    let more: [(&str, &[u8]); 4] = [
        ("build-script-build", b"x"),
        ("out/x", b""),
        ("invoked.timestamp", b""),
        ("invoked.timestamp", forged),
    ];
    for (i, (rel, body)) in more.into_iter().enumerate() {
        let u = unit(&format!("more{i}"), &[(rel, body)]);
        assert!(fresh(&u).unwrap_err().ends_with("(EPERM)"), "{rel}");
        fs::remove_dir_all(u).unwrap();
    }
    let u = unit("link", &[]);
    fs::remove_dir(u.join("out")).unwrap();
    std::os::unix::fs::symlink("/etc", u.join("out")).unwrap();
    assert!(fresh(&u).is_err());
    fs::remove_dir_all(u).unwrap();
}
