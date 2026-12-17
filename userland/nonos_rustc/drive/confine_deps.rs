// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The deps directories of the build a compile command cargo hands
//! rustc-test is of (confine.rs): the only `-L` a command may carry names
//! one of them, as `dependency=`.

use std::path::PathBuf;

/// The deps directories of the build the command is of: the profile
/// directory of `--out-dir` (`<dir>/<profile>/deps` or
/// `<dir>/<profile>/build/<unit>`), and, under `--target`, the one of
/// the target beside the one of the host. Empty when there is none.
pub fn deps_dirs(args: &[String]) -> Vec<PathBuf> {
    let out = value(args, "--out-dir").map(PathBuf::from);
    // A target named by its spec file is laid out under the stem.
    let target = value(args, "--target").map(|t| t.strip_suffix(".json").map_or(t, stem));
    let Some(out) = out else { return Vec::new() };
    let profile = match out.parent() {
        Some(p) if out.file_name().is_some_and(|n| n == "deps") => p,
        Some(p) if p.file_name().is_some_and(|n| n == "build") => match p.parent() {
            Some(pp) => pp,
            None => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    let (Some(name), Some(up)) = (profile.file_name(), profile.parent()) else { return Vec::new() };
    let base = match target {
        Some(t) if up.file_name().is_some_and(|n| n == t) => up.parent(),
        _ => Some(up),
    };
    let Some(base) = base else { return Vec::new() };
    let mut dirs = vec![base.join(name).join("deps")];
    if let Some(t) = target {
        dirs.push(base.join(t).join(name).join("deps"));
    }
    dirs
}

/// Whether the value of `--extern`, `[OPTS:]NAME[=PATH]`, names a file
/// directly in one of `deps`, or no file at all, a crate of the sysroot
/// such as `proc_macro`.
pub fn extern_in(value: &str, deps: &[PathBuf]) -> bool {
    match value.split_once('=') {
        None => true,
        Some((_, path)) => {
            let parent = std::path::Path::new(path).parent();
            !path.contains("/../") && parent.is_some_and(|p| deps.iter().any(|d| d.as_path() == p))
        }
    }
}

/// The name of the spec file at `path`.
fn stem(path: &str) -> &str {
    path.rsplit('/').next().map_or(path, |s| s)
}

/// The value of `flag` in `args`, as `flag VALUE` or `flag=VALUE`.
fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let eq = format!("{flag}=");
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == flag {
            return it.next().map(String::as_str);
        }
        if let Some(v) = a.strip_prefix(&eq) {
            return Some(v);
        }
    }
    None
}
