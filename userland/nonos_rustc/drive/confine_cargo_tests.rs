// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What cargo in this process may ask of rustc outside its Executor (a
//! probe), and how the variables of a command reach rustc (`--env-set`).

use super::tests::{argv, run, unit};
use super::*;

#[test]
fn the_probes_cargo_makes_are_probes() {
    assert!(probe(&argv("-vV")));
    let print = "- --crate-name ___ --print=file-names --crate-type bin --print=sysroot -Wwarnings";
    assert!(probe(&argv(print)));
    assert!(probe(&argv(
        "- --crate-name ___ --print=file-names --target x86_64-nonos-user --crate-type rlib"
    )));
}

#[test]
fn a_compile_or_another_print_is_not_a_probe() {
    for line in [
        "-V",
        "-vV src/lib.rs",
        "src/lib.rs --crate-name ___ --print=cfg",
        "- --crate-name a --print=cfg",
        "- --crate-name ___ --crate-type bin",
        "--crate-name ___ --print=cfg -",
        "build.rs --crate-name build_script_build --crate-type bin",
    ] {
        assert!(!probe(&argv(line)), "{line}");
    }
    assert!(!probe(&[]));
}

fn vars(list: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    list.iter().map(|(n, v)| (n.to_string(), v.map(str::to_string))).collect()
}

#[test]
fn the_variables_of_a_command_go_to_rustc_as_env_set() {
    let set = env::env_set(&vars(&[
        ("CARGO_PKG_NAME", Some("rg")),
        ("OUT_DIR", Some("/w/out/rg/build/a/out")),
        ("NUM", Some("a=b")),
        ("LD_LIBRARY_PATH", Some("/w/lib")),
        ("RUSTC_TEST_WORK", Some("/w")),
        ("RUSTC_LOG", None),
    ]));
    let want = "-Zunstable-options --env-set=CARGO_PKG_NAME=rg \
                --env-set=OUT_DIR=/w/out/rg/build/a/out --env-set=NUM=a=b";
    assert_eq!(set, Ok(argv(want)));
}

#[test]
fn no_variable_left_adds_no_argument() {
    assert_eq!(env::env_set(&[]), Ok(Vec::new()));
    assert_eq!(
        env::env_set(&vars(&[("RUSTC_LOG", None), ("LD_PRELOAD", Some("x"))])),
        Ok(Vec::new())
    );
}

#[test]
fn a_variable_that_steers_rustc_is_refused_with_its_name() {
    for bad in ["RUST_TARGET_PATH", "LLD_REPRODUCE", "RUSTC_TEST_SYSROOT"] {
        let refused = env::env_set(&vars(&[("OUT_DIR", Some("/o")), (bad, Some("/x"))]));
        assert_eq!(
            refused,
            Err(format!("{bad}: a variable that steers rustc or rust-lld (EPERM)"))
        );
    }
    let unset = env::env_set(&vars(&[("LLD_VERSION", None)]));
    assert!(unset.is_err(), "a variable cargo removes is refused by its name too");
}

#[test]
fn a_library_kind_that_reaches_the_linker_is_refused_with_env_set_on_the_line() {
    let set = env::env_set(&vars(&[("OUT_DIR", Some("/o"))])).unwrap();
    assert!(set.iter().any(|a| a == "-Zunstable-options"));
    for more in [
        " -l link-arg=--defsym=main=0",
        " -llink-arg=@/w/rsp",
        " -l link-arg:+x=y",
        " -l raw-dylib=k",
    ] {
        let mut line = unit(more);
        line.extend(set.iter().cloned());
        assert!(run(&line).is_err(), "{more}");
    }
    for more in ["", " -l static=z", " -l dylib=c", " -lz", " -l static:+whole-archive=z"] {
        let mut line = unit(more);
        line.extend(set.iter().cloned());
        assert_eq!(run(&line), Ok(()), "{more}");
    }
}

#[test]
fn a_flag_of_no_argument_grouped_before_a_checked_one_is_refused() {
    for more in
        [" -gllink-arg=x", " -Ollink-arg=x", " -vClink-arg=x", " -gL/p", " -gZpre-link-arg=x"]
    {
        assert!(run(&unit(more)).is_err(), "{more}");
    }
    assert_eq!(run(&argv("-vV")), Ok(()));
    assert_eq!(run(&unit(" -O -g")), Ok(()));
}
