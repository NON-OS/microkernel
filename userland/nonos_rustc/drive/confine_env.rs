// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the wrapper takes from its argv and its environment (ADR 0006,
//! rustc page, T3). cargo starts the wrapper with the RUSTC the runner set
//! (steps.rs) as argv[1], unchanged; a build script sets no argument, but
//! any variable of the compile of its own package (cargo::rustc-env). So
//! the sysroot comes from argv[1] alone, a variable that names a sysroot,
//! a target spec or an output of rust-lld is refused, and one that reaches
//! the linker or writes a report is removed before rustc runs.

use std::path::PathBuf;

/// The end of the RUSTC the runner sets when it carries a sysroot.
const TAIL: &str = "/bin/rustc";

/// The sysroot `prog`, argv[1] of the wrapper, names: an absolute path
/// ending in /bin/rustc, minus that end. None for any other value.
pub fn sysroot(prog: &str) -> Option<PathBuf> {
    let root = prog.strip_suffix(TAIL)?;
    (root.starts_with('/') && root.len() > 1).then(|| PathBuf::from(root))
}

/// Whether `prog`, argv[1] of this program, is the RUSTC of a cargo:
/// `rustc`, or the path of `sysroot`.
pub fn is_wrapper(prog: &str) -> bool {
    prog == "rustc" || sysroot(prog).is_some()
}

/// A variable refused: the sysroot the wrapper once read, the target spec
/// path rustc searches (RUST_TARGET_PATH), and every variable of rust-lld
/// (LLD_REPRODUCE writes a tar of all link inputs where it names).
fn refused(name: &str) -> bool {
    matches!(name, "RUSTC_TEST_SYSROOT" | "RUST_TARGET_PATH") || name.starts_with("LLD_")
}

/// A variable removed before rustc runs: the loader variables, which cargo
/// sets itself and which reach the linker of the Linux reference, the ICE
/// report directory, and the variables of the runner.
pub fn removed(name: &str) -> bool {
    name == "RUSTC_ICE" || name.starts_with("LD_") || name.starts_with("RUSTC_TEST_")
}

/// Ok when no name of `names` is refused, else the first, and why.
pub fn check(names: &[String]) -> Result<(), String> {
    match names.iter().find(|n| refused(n)) {
        Some(n) => Err(format!("{n}: a variable that steers rustc or rust-lld (EPERM)")),
        None => Ok(()),
    }
}
