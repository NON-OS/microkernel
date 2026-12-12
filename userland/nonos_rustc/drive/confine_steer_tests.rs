// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The linker and feature keys of confine_flags.rs, and what the wrapper
//! takes from argv and its environment (confine_env.rs).

use super::tests::{argv, run, LLD, TD};
use super::*;

#[test]
fn the_check_holds_on_the_command_with_the_host_flags_added() {
    let script = format!("rustc --crate-type proc-macro --out-dir {TD}/release/deps");
    assert_eq!(run(&argv(&format!("{script} {LLD} -Clinker-flavor=ld.lld"))), Ok(()));
    let other = format!("-Clink-arg=-o{TD}/x86_64-nonos-user/release/deps/other");
    assert!(run(&argv(&format!("{script} {LLD} {other}"))).is_err());
}

#[test]
fn a_linker_other_than_the_host_flags_is_refused() {
    let script = format!("rustc build.rs --out-dir {TD}/release/build/a-1f");
    for more in [
        "-Clinker=/w/out/cc",
        "-C linker=/w/out/cc",
        "--codegen=linker=cc",
        "-Clinker_flavor=gcc",
        "-Clink-self-contained=y",
        "-C link_self_contained=+linker",
        "-Zlinker-features=+lld",
        "-Zlinker-features=-lld",
    ] {
        assert!(run(&argv(&format!("{script} {more}"))).is_err(), "{more}");
    }
    // The flavor of the host flags, on a command they were not added to.
    let flavor = argv(&format!("{script} -Clinker-flavor=ld.lld"));
    assert!(check(&flavor, None, &[], &deps_dirs(&flavor)).is_err());
}

#[test]
fn a_feature_list_or_crate_attribute_is_refused_and_none_allowed_after_the_check() {
    for more in [
        "-Zallow-features=link_arg_attribute",
        "-Z allow-features=",
        "-Zallow_features=",
        "-Zcrate-attr=feature(link_arg_attribute)",
        "-Z crate_attr=no_std",
    ] {
        assert!(run(&argv(&format!("rustc -vV {more}"))).is_err(), "{more}");
    }
    // The wrapper puts it on after the check, which would refuse it.
    assert_eq!(NO_FEATURES, "-Zallow-features=");
    assert!(run(&argv(&format!("rustc -vV {NO_FEATURES}"))).is_err());
}

#[test]
fn the_sysroot_comes_from_argv_alone() {
    assert_eq!(env::sysroot("/w/rust/bin/rustc"), Some(PathBuf::from("/w/rust")));
    for prog in ["rustc", "w/rust/bin/rustc", "/bin/rustc", "/w/rust/bin/rustc2", "/w/rust"] {
        assert_eq!(env::sysroot(prog), None, "{prog}");
    }
    assert!(env::is_wrapper("rustc") && env::is_wrapper("/w/rust/bin/rustc"));
    assert!(!env::is_wrapper("resume") && !env::is_wrapper("3") && !env::is_wrapper("bin/rustc"));
}

#[test]
fn a_variable_that_steers_rustc_is_refused_and_one_of_the_runner_removed() {
    let names = |l: &str| l.split(' ').map(str::to_string).collect::<Vec<_>>();
    let base = "PATH CARGO_PKG_NAME LD_LIBRARY_PATH RUSTC_ICE RUSTC_TEST_TARGET";
    assert_eq!(env::check(&names(base)), Ok(()));
    for bad in ["RUSTC_TEST_SYSROOT", "RUST_TARGET_PATH", "LLD_REPRODUCE", "LLD_VERSION"] {
        assert!(env::check(&names(&format!("{base} {bad}"))).is_err(), "{bad}");
    }
    for gone in ["LD_PRELOAD", "LD_LIBRARY_PATH", "RUSTC_ICE", "RUSTC_TEST_WORK"] {
        assert!(env::removed(gone), "{gone}");
    }
    for kept in ["PATH", "CARGO_PKG_NAME", "OUT_DIR", "RUSTC"] {
        assert!(!env::removed(kept), "{kept}");
    }
}
