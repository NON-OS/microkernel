// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a command cargo hands rustc-test may carry before rustc
//! runs (ADR 0006, rustc page, T3 of its fourth review). A build script
//! reaches a command through the directives cargo reads from its output,
//! and a crate through the rustflags of its profiles, so the command is
//! refused when it carries: `-o`, `--sysroot`, or an `--emit` or
//! `--print` naming a path (confine_output.rs); a `-C link-arg` or
//! `-C link-args` other than the runtime object of the sysroot, or a
//! `-Z pre-link-arg*`; a `-L` other than `dependency=` naming exactly a
//! deps directory of this build; a `-l` whose name holds `/` or `..`,
//! that carries `+verbatim`, or whose kind is other than `static`,
//! `dylib` or `framework`; an `@` argument file, which rustc would read
//! for more of the same; a flag of no argument grouped before others, as
//! getopts reads `-gl x` as `-l x`; a linker, a linker flavor or a
//! self-contained link other than the host flags rustc-test adds, a
//! feature list or crate attribute of its own, or a `-C` or `-Z` key cargo
//! does not pass on its own (confine_flags.rs); an `--extern` file outside the
//! deps directories (confine_deps.rs). The deps directories
//! come from `--out-dir` and `--target`, which cargo alone sets
//! (confine_deps.rs). The variables of a command are confine_env.rs. A
//! probe, the one command cargo runs outside its Executor, is `-vV` or a
//! `--print` of the crate `___` read from `-` (`probe`).

use std::path::{Path, PathBuf};

#[path = "confine_deps.rs"]
mod deps;
#[path = "confine_env.rs"]
pub mod env;
#[path = "confine_flags.rs"]
mod flags;
#[path = "confine_output.rs"]
mod output;

pub use deps::deps_dirs;
pub use flags::NO_FEATURES;

type Res = Result<(), String>;

/// Whether `args`, the arguments of rustc, are a probe cargo makes of it:
/// `-vV` alone, or a compile of `-` named `___` that prints.
#[must_use]
pub fn probe(args: &[String]) -> bool {
    let named = args.windows(2).any(|w| w[0] == "--crate-name" && w[1] == "___");
    let prints = args.iter().any(|a| a.starts_with("--print"));
    args == ["-vV"] || (args.first().is_some_and(|a| a == "-") && named && prints)
}

/// Ok when no argument of `args` reaches the link beyond what rustc-test
/// sets: `own` is the runtime object its flags link, `host` the linker
/// flags it adds to a build script, `deps` the deps directories of the
/// build.
///
/// # Errors
///
/// The first argument refused, and why.
pub fn check(args: &[String], own: Option<&Path>, host: &[String], deps: &[PathBuf]) -> Res {
    let next = |i: usize| args.get(i + 1).map_or("", String::as_str);
    for (i, a) in args.iter().enumerate() {
        let refused = |why: &str| Err(format!("{a}: {why} (EPERM)"));
        if a.starts_with('@') {
            return refused("an argument file");
        }
        // getopts reads `-gl x` as `-g` then `-l x`: a flag that takes no
        // argument may not lead a group the checks below would not see.
        let grouped = a.len() > 2 && !a.starts_with("--") && a != "-vV";
        if grouped && matches!(a.as_bytes(), [b'-', b'g' | b'O' | b'h' | b'v' | b'V', ..]) {
            return refused("short flags grouped");
        }
        output::output(a, next(i)).or_else(refused)?;
        if let Some((c, unstable)) = flags::codegen_arg(a, next(i)) {
            flags::held(c, unstable, own, host).or_else(refused)?;
        }
        let krate = if a == "--extern" { Some(next(i)) } else { a.strip_prefix("--extern=") };
        if krate.is_some_and(|k| !deps::extern_in(k, deps)) {
            return refused("an extern crate outside the deps directories of this build");
        }
        let search = if a == "-L" { Some(next(i)) } else { a.strip_prefix("-L") };
        if let Some(s) = search {
            let dep = s.strip_prefix("dependency=").map(Path::new);
            if !dep.is_some_and(|d| deps.iter().any(|k| k.as_path() == d)) {
                return refused("a link search outside the deps directories of this build");
            }
        }
        let lib = if a == "-l" { Some(next(i)) } else { a.strip_prefix("-l") };
        if let Some(l) = lib {
            // With no '/', a name is searched as libNAME in the -L
            // directories, never opened as a path, dots or not.
            if l.is_empty() || l.starts_with('-') || l.contains('/') {
                return refused("a library named by a path");
            }
            let kind = l.split_once('=').map_or("", |(kind, _)| kind);
            if kind.contains("verbatim") {
                return refused("a library named verbatim");
            }
            // link-arg passes its value to the linker as it stands, once
            // -Zunstable-options is on the line (`--env-set` puts it there).
            let base = kind.split(':').next().unwrap_or_default();
            if !matches!(base, "" | "static" | "dylib" | "framework") {
                return refused("a library kind rustc-test does not take");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "confine_cargo_tests.rs"]
mod cargo_tests;
#[cfg(test)]
#[path = "confine_output_tests.rs"]
mod output_tests;
#[cfg(test)]
#[path = "confine_steer_tests.rs"]
mod steer_tests;
#[cfg(test)]
#[path = "confine_tests.rs"]
mod tests;
