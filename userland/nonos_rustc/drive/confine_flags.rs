// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `-C` and `-Z` arguments of a compile command (confine.rs): a link
//! argument only as rustc-test sets it, a `-Z` key only of those cargo
//! passes, and the keys that pick the linker or open a feature gate. A build script reaches neither by a
//! directive, so each is held to what rustc-test sets: the linker, its
//! flavor and a self-contained link only as the host flags of a build
//! script (config.rs), and no feature list or crate attribute at all,
//! since rustc-test puts `NO_FEATURES` on every command after the check
//! (cargo_exec.rs). With it a crate that names
//! `#![feature(link_arg_attribute)]` in its source, and so link arguments
//! no command carries, fails with E0725.

use std::path::Path;

/// The `-Z` keys a command may carry, those cargo passes on a build with
/// no unstable feature of its own: `unstable-options` also comes with
/// `--env-set` (confine_env.rs). Every other key is refused, as one can
/// write files where it names or change what rustc reads.
const UNSTABLE: &[&str] = &[
    "unstable-options",
    "embed-metadata",
    "binary-dep-depinfo",
    "checksum-hash-algorithm",
    "remap-path-scope",
];

/// The `-C` keys a command may carry beside the link and linker keys,
/// those cargo passes for a profile, and the target features and CPU, which
/// change only the code made. Every other key is refused: among them
/// `llvm-args`, which LLVM reads `@` files for, `incremental`, whose
/// directory rustc decodes, and the profile files.
const CODEGEN: &[&str] = &[
    "opt-level",
    "debuginfo",
    "codegen-units",
    "metadata",
    "extra-filename",
    "strip",
    "panic",
    "lto",
    "embed-bitcode",
    "debug-assertions",
    "overflow-checks",
    "target-feature",
    "target-cpu",
];

/// The value of the `-C` or `-Z` argument `a`, `next` the argument after
/// it, and whether it is `-Z`.
pub fn codegen_arg<'a>(a: &'a str, next: &'a str) -> Option<(&'a str, bool)> {
    match a {
        "-C" | "--codegen" => Some((next, false)),
        "-Z" => Some((next, true)),
        _ => match a.strip_prefix("-Z") {
            Some(c) => Some((c, true)),
            None => ["-C", "--codegen="].iter().find_map(|p| a.strip_prefix(p)).map(|c| (c, false)),
        },
    }
}

/// Ok when the `-C` (or, `unstable`, `-Z`) value `c` reaches the link only
/// as rustc-test sets it: `own` is the runtime object its flags link,
/// `host` the host flags it added.
pub fn held(
    c: &str,
    unstable: bool,
    own: Option<&Path>,
    host: &[String],
) -> Result<(), &'static str> {
    let key = c.split_once('=').map_or(c, |(k, _)| k).replace('_', "-");
    let own_arg = own.map(|o| format!("link-arg={}", o.display()));
    let is_own = own.is_some_and(Path::is_absolute) && own_arg.as_deref() == Some(c);
    if matches!(key.as_str(), "link-arg" | "link-args" | "pre-link-arg" | "pre-link-args")
        && !is_own
    {
        return Err("a link argument rustc-test did not set");
    }
    if unstable && !UNSTABLE.contains(&key.as_str()) {
        return Err("a -Z option rustc-test does not take");
    }
    let named = CODEGEN.contains(&key.as_str()) || LINKER.contains(&key.as_str());
    if !unstable && !named && !is_own {
        return Err("a -C option cargo does not pass");
    }
    // cargo names a unit `-<hash>`; anything else could reach a path.
    let extra = c.strip_prefix("extra-filename=");
    if extra.is_some_and(|v| {
        !v.strip_prefix('-').is_some_and(|h| h.bytes().all(|b| b.is_ascii_alphanumeric()))
    }) {
        return Err("an extra file name other than cargo gives");
    }
    steer(&key, c, host)
}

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
