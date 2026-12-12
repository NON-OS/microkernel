// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a compile command cargo hands rustc-test may carry before rustc
//! runs (ADR 0006, rustc page, T3 of its fourth review). A build script
//! reaches the link only through the directives cargo reads from its
//! output, so the command is refused when it carries: a `-C link-arg` or
//! `-C link-args` other than the runtime object of the sysroot, or a
//! `-Z pre-link-arg*`; a `-L` other than `dependency=` naming exactly a
//! deps directory of this build; a `-l` whose name holds `/` or `..`, or
//! that carries `+verbatim`; an `@` argument file, which rustc would read
//! for more of the same; a linker, a linker flavor or a self-contained
//! link other than the host flags rustc-test adds, or a feature list or
//! crate attribute of its own (confine_flags.rs). The deps directories
//! come from `--out-dir` and `--target`, which cargo alone sets
//! (confine_deps.rs). What the wrapper takes from argv and from its
//! environment is confine_env.rs.

use std::path::{Path, PathBuf};

#[path = "confine_deps.rs"]
mod deps;
#[path = "confine_env.rs"]
pub mod env;
#[path = "confine_flags.rs"]
mod flags;

pub use deps::deps_dirs;
pub use flags::NO_FEATURES;

type Res = Result<(), String>;

/// Ok when no argument of `args` reaches the link beyond what rustc-test
/// sets: `own` is the runtime object its flags link, `host` the linker
/// flags it adds to a build script, `deps` the deps directories of the
/// build. Else the argument refused, and why.
pub fn check(args: &[String], own: Option<&Path>, host: &[String], deps: &[PathBuf]) -> Res {
    let next = |i: usize| args.get(i + 1).map_or("", String::as_str);
    for (i, a) in args.iter().enumerate() {
        let refused = |why: &str| Err(format!("{a}: {why} (EPERM)"));
        if a.starts_with('@') {
            return refused("an argument file");
        }
        let codegen = match a.as_str() {
            "-C" | "--codegen" | "-Z" => Some(next(i)),
            _ => ["-C", "--codegen=", "-Z"].iter().find_map(|p| a.strip_prefix(p)),
        };
        if let Some(c) = codegen {
            let key = c.split_once('=').map_or(c, |(k, _)| k).replace('_', "-");
            let own_arg = own.map(|o| format!("link-arg={}", o.display()));
            let is_own = own.is_some_and(|o| o.is_absolute()) && own_arg.as_deref() == Some(c);
            if matches!(key.as_str(), "link-arg" | "link-args" | "pre-link-arg" | "pre-link-args")
                && !is_own
            {
                return refused("a link argument rustc-test did not set");
            }
            flags::steer(&key, c, host).or_else(refused)?;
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
            if l.split_once('=').is_some_and(|(kind, _)| kind.contains("verbatim")) {
                return refused("a library named verbatim");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "confine_steer_tests.rs"]
mod steer_tests;
#[cfg(test)]
#[path = "confine_tests.rs"]
mod tests;
