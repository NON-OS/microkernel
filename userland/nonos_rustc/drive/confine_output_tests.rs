// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The files a command names (confine_output.rs, confine_deps.rs) and the
//! `-C` and `-Z` keys it may carry (confine_flags.rs).

use super::tests::{run, unit, TD};

#[test]
fn an_extern_crate_outside_the_deps_directories_is_refused() {
    let deps = format!("{TD}/x86_64-nonos-user/release/deps");
    let host = format!("{TD}/release/deps");
    for held in [
        format!(" --extern a={deps}/liba-1f.rlib"),
        format!(" --extern=noprelude:b={host}/libb-2e.rmeta"),
        " --extern proc_macro".to_string(),
    ] {
        assert_eq!(run(&unit(&held)), Ok(()), "{held}");
    }
    for out in [
        " --extern a=/w/crate/liba.rlib".to_string(),
        format!(" --extern a={deps}/../liba.rlib"),
        format!(" --extern a={deps}/sub/liba.rlib"),
        " --extern=a=liba.rlib".to_string(),
    ] {
        assert!(run(&unit(&out)).is_err(), "{out}");
    }
}

#[test]
fn a_z_option_rustc_test_does_not_take_is_refused() {
    for held in [" -Zunstable-options", " -Z embed-metadata=no", " -Zremap_path_scope=macro"] {
        assert_eq!(run(&unit(held)), Ok(()), "{held}");
    }
    for out in [
        " -Zls=y",
        " -Z self-profile=/w/x",
        " -Zdump-mir-dir=/w",
        " -Z",
        " -Zforce-unstable-if-unmarked",
    ] {
        assert!(run(&unit(out)).is_err(), "{out}");
    }
}

#[test]
fn an_output_path_or_a_sysroot_is_refused() {
    for out in [
        " -o /w/rust/lib/rustlib/x86_64-nonos-user/lib/libcore.rlib",
        " -o/w/x",
        " --sysroot=/w/crate/evil",
        " --sysroot /w/crate/evil",
        " --emit=link=/w/x",
        " --emit dep-info,metadata=/w/x",
        " --print=cfg=/w/x",
        " --print crate-name=/w/x",
    ] {
        assert!(run(&unit(out)).is_err(), "{out}");
    }
    assert_eq!(run(&unit(" --emit=dep-info,metadata,link --print=cfg")), Ok(()));
}

#[test]
fn a_codegen_option_cargo_does_not_pass_is_refused() {
    let held = " -C opt-level=3 -Cdebuginfo=0 -Ccodegen-units=1 -C metadata=a1 -C extra-filename=-9f2e \
                -Cstrip=debuginfo -Cpanic=abort -Clto=fat -Cembed-bitcode=no -Ctarget-feature=+crt-static";
    assert_eq!(run(&unit(held)), Ok(()));
    for out in [
        " -Cllvm-args=@/etc/secret",
        " -C llvm-args=-info-output-file=/w/x",
        " -Cincremental=/w/crate/inc",
        " -Cprofile-use=/w/p.profdata",
        " -Cprofile-generate=/w/p",
        " -Clinker-plugin-lto=/w/p.so",
        " -Cpasses=x",
        " -C extra-filename=/../../x",
        " -C extra-filename=-a/b",
    ] {
        assert!(run(&unit(out)).is_err(), "{out}");
    }
}
