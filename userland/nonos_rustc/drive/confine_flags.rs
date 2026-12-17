// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `-C` and `-Z` keys of a compile command that pick the linker or
//! open a feature gate (confine.rs). A build script reaches neither by a
//! directive, so each is held to what rustc-test sets: the linker, its
//! flavor and a self-contained link only as the host flags of a build
//! script (config.rs), and no feature list or crate attribute at all,
//! since rustc-test puts `NO_FEATURES` on every command after the check
//! (cargo_exec.rs). With it a crate that names
//! `#![feature(link_arg_attribute)]` in its source, and so link arguments
//! no command carries, fails with E0725.

/// The argument rustc-test puts on every command after the check: no
/// feature of rustc is allowed.
pub const NO_FEATURES: &str = "-Zallow-features=";

/// The keys whose value is the linker or how rustc runs it.
const LINKER: &[&str] = &["linker", "linker-flavor", "link-self-contained", "linker-features"];

/// Ok when the `-C` or `-Z` argument `c`, of key `key` (`_` read as `-`),
/// is one rustc-test sets: `host` holds the host flags it added.
pub fn steer(key: &str, c: &str, host: &[String]) -> Result<(), &'static str> {
    if matches!(key, "allow-features" | "crate-attr") {
        return Err("a feature list or crate attribute rustc-test did not set");
    }
    if LINKER.contains(&key) && !host.iter().any(|h| h.strip_prefix("-C") == Some(c)) {
        return Err("a linker rustc-test did not set");
    }
    Ok(())
}
