// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The variables cargo sets on a compile command it hands rustc-test
//! (ADR 0006, rustc page, T3). A build script sets any variable of the
//! compile of its own package (cargo::rustc-env), and rustc runs in this
//! process, so none is set on the process: each goes to rustc as
//! `--env-set`, which only `env!` and `option_env!` read. A variable that
//! names a sysroot, a target spec or an output of rust-lld is refused all
//! the same, and one of the loader, the ICE report or the runner dropped.

/// A variable refused: the sysroot rustc-test once read, the target spec
/// path rustc searches (RUST_TARGET_PATH), and every variable of rust-lld
/// (LLD_REPRODUCE writes a tar of all link inputs where it names).
fn refused(name: &str) -> bool {
    matches!(name, "RUSTC_TEST_SYSROOT" | "RUST_TARGET_PATH") || name.starts_with("LLD_")
}

/// A variable dropped: the loader variables, which cargo sets itself, the
/// ICE report directory, and the variables of the runner.
#[must_use]
pub fn removed(name: &str) -> bool {
    name == "RUSTC_ICE" || name.starts_with("LD_") || name.starts_with("RUSTC_TEST_")
}

/// Ok when no name of `names` is refused.
///
/// # Errors
///
/// The first name refused, and why.
pub fn check(names: &[String]) -> Result<(), String> {
    match names.iter().find(|n| refused(n)) {
        Some(n) => Err(format!("{n}: a variable that steers rustc or rust-lld (EPERM)")),
        None => Ok(()),
    }
}

/// The arguments that give rustc the variables `vars` of a command, those
/// removed left out: `-Zunstable-options`, which `--env-set` needs, then
/// one `--env-set=NAME=VALUE` each; none when no variable is left.
///
/// # Errors
///
/// The first variable refused, and why.
pub fn env_set(vars: &[(String, Option<String>)]) -> Result<Vec<String>, String> {
    let names: Vec<String> = vars.iter().map(|(n, _)| n.clone()).collect();
    check(&names)?;
    let set: Vec<String> = vars
        .iter()
        .filter(|(n, _)| !removed(n))
        .filter_map(|(n, v)| v.as_ref().map(|v| format!("--env-set={n}={v}")))
        .collect();
    if set.is_empty() {
        return Ok(set);
    }
    Ok([vec!["-Zunstable-options".to_string()], set].concat())
}
