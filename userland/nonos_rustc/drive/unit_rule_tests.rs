// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{clean, normal, program_outside, unit_dir, Build};
use std::path::Path;

const T: &str = "/tmp/rustc/b.1/child/cargo/rg";
const C: &str = "serde-0123456789abcdef";

fn build() -> Build<'static> {
    Build { target_dir: Path::new(T), triple: "x86_64-unknown-nonos" }
}

fn unit(out: &str) -> Result<String, String> {
    unit_dir(&build(), Path::new(out)).map(|u| u.display().to_string())
}

#[test]
fn the_two_shapes_of_a_unit_directory_are_its_root() {
    assert_eq!(unit(&format!("{T}/release/build/{C}/out")), Ok(format!("{T}/release/build/{C}")));
    let target = format!("{T}/x86_64-unknown-nonos/release/build/{C}");
    assert_eq!(unit(&format!("{target}/out")), Ok(target));
    assert!(unit(&format!("{T}/release/build/a_b-c-ffffffffffffffff/out")).is_ok());
}

#[test]
fn every_wider_or_other_directory_is_refused() {
    let refused = [
        format!("{T}/out"),
        format!("{T}/release/out"),
        format!("{T}/release/deps/out"),
        format!("{T}/release/build/out"),
        format!("{T}/release/build/{C}/x/out"),
        format!("{T}/other/release/build/{C}/out"),
        format!("{T}x/release/build/{C}/out"),
        format!("/tmp/rustc/b.1/child/cargo/other/release/build/{C}/out"),
        format!("{T}/release/build/serde-0123456789abcde/out"),
        format!("{T}/release/build/serde-0123456789abcdef0/out"),
        format!("{T}/release/build/serde-0123456789ABCDEF/out"),
        format!("{T}/release/build/-0123456789abcdef/out"),
        format!("{T}/release/build/{C}/../{C}/out"),
        format!("{T}/release/build/./{C}/out"),
        format!("{T}/release//build/{C}/out"),
        format!("{T}/release/build/{C}/output"),
        format!("child/cargo/rg/release/build/{C}/out"),
    ];
    for out in refused {
        let why = unit(&out).expect_err(&out);
        assert!(why.ends_with("(EPERM)"), "{out}: {why}");
    }
}

#[test]
fn a_root_of_another_target_directory_is_refused_by_its_build() {
    let other = Build { target_dir: Path::new("/tmp/rustc/b.1/child/cargo/links"), triple: "x" };
    assert!(unit_dir(&other, Path::new(&format!("{T}/release/build/{C}/out"))).is_err());
    let wide = Build { target_dir: Path::new("/tmp/rustc/b.1/child/cargo"), triple: "x" };
    assert!(unit_dir(&wide, Path::new(&format!("{T}/release/build/{C}/out"))).is_err());
}

#[test]
fn a_run_or_target_directory_must_be_normal_and_clean() {
    assert!(normal(Path::new(T)) && clean(Path::new(T)));
    for p in ["/", "rel/x", "/a/../b", "/a/./b", "/a//b", "/a/b/"] {
        assert!(!normal(Path::new(p)), "{p}");
    }
    let not_utf8 = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"/a/\xff");
    assert!(!normal(Path::new(not_utf8)));
    for p in ["/a b", "/a=b", "/a\"b", "/a\\b", "/a'b", "/a{b", "/a}b", "/a\u{e9}b", "/a\tb"] {
        assert!(!clean(Path::new(p)), "{p}");
    }
}

#[test]
fn a_bad_byte_in_the_unit_directory_is_einval() {
    let triple = "x86=64";
    let b = Build { target_dir: Path::new(T), triple };
    let why = unit_dir(&b, Path::new(&format!("{T}/{triple}/release/build/{C}/out"))).unwrap_err();
    assert!(why.ends_with("(EINVAL)"), "{why}");
}

#[test]
fn the_program_lies_outside_the_root() {
    let u = Path::new("/r/release/build/a-0123456789abcdef");
    assert!(program_outside(
        u,
        Path::new("/r/release/build/a-fedcba9876543210/build-script-build")
    )
    .is_ok());
    assert!(program_outside(u, &u.join("build-script-build")).is_err());
    assert!(program_outside(u, Path::new("build-script-build")).is_err());
}
