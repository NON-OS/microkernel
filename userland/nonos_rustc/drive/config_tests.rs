// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::spec_flag;

fn argv(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_string).collect()
}

#[test]
fn the_nonos_target_gets_the_flag() {
    let line = argv("rustc --edition=2024 --target x86_64-nonos-user work/hello.rs");
    assert_eq!(spec_flag(&line), Some("-Zunstable-options"));
}

#[test]
fn the_joined_target_form_gets_the_flag() {
    let line = argv("rustc - --crate-name ___ --target=x86_64-nonos-user --print=cfg");
    assert_eq!(spec_flag(&line), Some("-Zunstable-options"));
}

#[test]
fn a_line_with_the_flag_gets_no_second() {
    let line = argv("rustc -Zunstable-options --env-set=A=b --target x86_64-nonos-user x.rs");
    assert_eq!(spec_flag(&line), None);
}

#[test]
fn the_split_flag_counts_as_given() {
    let line = argv("rustc -Z unstable-options --target x86_64-nonos-user x.rs");
    assert_eq!(spec_flag(&line), None);
}

#[test]
fn a_builtin_target_gets_no_flag() {
    let line = argv("rustc --target x86_64-unknown-linux-musl build.rs");
    assert_eq!(spec_flag(&line), None);
}

#[test]
fn a_line_with_no_target_gets_no_flag() {
    assert_eq!(spec_flag(&argv("rustc build.rs")), None);
}

#[test]
fn the_target_name_as_a_path_gets_no_flag() {
    let line = argv("rustc --out-dir x86_64-nonos-user --crate-name t x.rs");
    assert_eq!(spec_flag(&line), None);
}
