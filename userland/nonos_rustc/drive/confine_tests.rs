// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The confinement of confine.rs on the commands cargo gives rustc-test:
//! the commands of a build pass, each directive of T3 is refused.

use super::*;

const RT: &str = "/w/rust/lib/rustlib/x86_64-nonos-user/lib/nonos_rt.o";
pub(super) const TD: &str = "/w/out/rg";
pub(super) const LLD: &str = "-Clinker=/w/rust/lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld";

pub(super) fn argv(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_string).collect()
}

/// A command of the target unit `a` of the build, with `more` after it.
pub(super) fn unit(more: &str) -> Vec<String> {
    let base = format!(
        "rustc --crate-name a --edition=2021 src/lib.rs --crate-type lib \
         --out-dir {TD}/x86_64-nonos-user/release/deps --target x86_64-nonos-user \
         -L dependency={TD}/x86_64-nonos-user/release/deps -L dependency={TD}/release/deps \
         -Clink-arg={RT}"
    );
    argv(&format!("{base}{more}"))
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    let host = [LLD.to_string(), "-Clinker-flavor=ld.lld".to_string()];
    check(args, Some(Path::new(RT)), &host, &deps_dirs(args))
}

#[test]
fn the_deps_directories_are_those_of_the_layout_cargo_holds() {
    let dirs = deps_dirs(&unit(""));
    let want = [format!("{TD}/release/deps"), format!("{TD}/x86_64-nonos-user/release/deps")];
    assert_eq!(dirs, want.iter().map(PathBuf::from).collect::<Vec<_>>());
    let script = argv(&format!("rustc build.rs --out-dir {TD}/release/build/a-1f"));
    assert_eq!(deps_dirs(&script), vec![PathBuf::from(format!("{TD}/release/deps"))]);
    let json = argv(&format!("rustc --out-dir={TD}/t/release/deps --target=/s/t.json"));
    assert_eq!(deps_dirs(&json)[1], PathBuf::from(format!("{TD}/t/release/deps")));
    assert!(deps_dirs(&argv("rustc -vV")).is_empty());
    assert!(deps_dirs(&argv("rustc --out-dir /w/elsewhere")).is_empty());
}

#[test]
fn the_commands_of_a_build_pass() {
    assert_eq!(run(&unit("")), Ok(()));
    assert_eq!(run(&unit(" -l static=onig -l dylib=c:renamed --cfg feature=\"std\"")), Ok(()));
    assert_eq!(run(&argv("rustc -vV")), Ok(()));
    let script = argv(&format!(
        "rustc build.rs --out-dir {TD}/release/build/a-1f -L dependency={TD}/release/deps"
    ));
    assert_eq!(run(&script), Ok(()));
}

#[test]
fn a_link_argument_a_script_adds_is_refused_in_every_spelling() {
    let other = format!("-o{TD}/x86_64-nonos-user/release/deps/other");
    for more in [
        format!(" -C link-arg={other}"),
        format!(" -Clink-arg={other}"),
        format!(" --codegen=link-arg={other}"),
        format!(" --codegen link_arg={other}"),
        format!(" -C link-args={other}"),
        " -C link-arg=-T/w/x.ld".to_string(),
        format!(" -Z pre-link-arg={other}"),
        format!(" -Zpre-link-args={other}"),
        format!(" -Clink-arg=rel{RT}"),
    ] {
        assert!(run(&unit(&more)).is_err(), "{more}");
    }
    // The runtime object is own only as an absolute path.
    assert!(check(&argv("rustc -Clink-arg=w/rt.o"), Some(Path::new("w/rt.o")), &[], &[]).is_err());
    assert!(check(&argv(&format!("rustc -Clink-arg={RT}")), None, &[], &[]).is_err());
}

#[test]
fn a_link_search_outside_the_deps_directories_is_refused() {
    for more in [
        format!(" -L dependency={TD}/x86_64-nonos-user/release/build/b-2e/out"),
        format!(" -L dependency={TD}/release/deps/../../x86_64-nonos-user/release/deps"),
        format!(" -L native={TD}/release/deps"),
        format!(" -L {TD}/release/deps"),
        " -Lnative=/w/rust/lib".to_string(),
        " -Ldependency=/w/rust/lib/rustlib/x86_64-nonos-user/lib".to_string(),
        " -L all=/tmp".to_string(),
        " -L".to_string(),
    ] {
        assert!(run(&unit(&more)).is_err(), "{more}");
    }
}

#[test]
fn a_library_named_by_a_path_or_verbatim_is_refused() {
    for more in [
        " -l static:+verbatim=../x.a",
        " -l static:+verbatim=x.a",
        " -l static=../x",
        " -l static=a/b",
        " -lstatic=../../x",
        " -l dylib=c:../x",
        " -l -C",
        " -l",
    ] {
        assert!(run(&unit(more)).is_err(), "{more}");
    }
}

#[test]
fn an_argument_file_is_refused() {
    assert!(run(&unit(" @/w/out/args")).is_err());
}
