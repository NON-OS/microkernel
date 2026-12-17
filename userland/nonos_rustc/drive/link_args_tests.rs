// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::process::Command;

use super::lld_args;

fn strings(cmd: &Command) -> Vec<String> {
    lld_args(cmd)
        .expect("a rust-lld command")
        .iter()
        .map(|a| a.to_str().expect("utf-8").to_owned())
        .collect()
}

#[test]
fn a_command_for_rust_lld_is_ld_lld_with_the_same_arguments() {
    let mut cmd = Command::new("/s/lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld");
    cmd.args(["-flavor", "gnu", "-o", "/b/hello", "/b/hello.o"]);
    assert_eq!(strings(&cmd), ["ld.lld", "-flavor", "gnu", "-o", "/b/hello", "/b/hello.o"]);
}

#[test]
fn rust_lld_by_its_bare_name_is_answered() {
    assert_eq!(strings(&Command::new("rust-lld")), ["ld.lld"]);
}

#[test]
fn a_linker_that_is_not_rust_lld_is_refused() {
    for program in ["cc", "/usr/bin/ld", "ld.lld", "/s/bin/rust-lld-x", "/s/rust-lld/cc", ""] {
        let e = lld_args(&Command::new(program)).expect_err(program);
        assert_eq!(e.kind(), std::io::ErrorKind::NotFound, "{program}");
    }
}

#[test]
fn a_command_with_a_directory_of_its_own_is_refused() {
    let mut cmd = Command::new("rust-lld");
    cmd.current_dir("/tmp/elsewhere");
    let e = lld_args(&cmd).expect_err("a directory of its own");
    assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
}
