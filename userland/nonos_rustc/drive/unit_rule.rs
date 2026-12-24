// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The unit directory a build script is rooted at (ADR 0006, side child
//! page): `U`, the parent of the `OUT_DIR` cargo made, held to exactly the
//! shape `<T>/release/build/<name>-<16 hex>` or the same below
//! `<T>/<triple>`, `<T>` the target directory of this build, so a root
//! never holds `deps/`, a compiled script, the uplifted binary or another
//! unit. Pure: paths in, a refusal with its errno or `U` out.

use std::path::{Path, PathBuf};

/// The build a script belongs to: its target directory and target triple.
pub struct Build<'a> {
    pub target_dir: &'a Path,
    pub triple: &'a str,
}

/// `p` absolute and UTF-8, each component normal: no `.`, `..`, empty or
/// trailing component, so it is the path the kernel normalizes it to.
pub fn normal(p: &Path) -> bool {
    // Read as text: `components` folds `.` and repeated separators away.
    let Some(text) = p.to_str() else { return false };
    let mut parts = text.split('/');
    p.is_absolute()
        && parts.next() == Some("")
        && parts.all(|c| !c.is_empty() && c != "." && c != "..")
}

/// Every byte printable ASCII and none of `=`, which ends a field of the
/// start line of the kernel, `"`, a backslash and `'`, which a TOML string reads,
/// or `{` and `}`, which `build.build-dir` reads as a template.
pub fn clean(p: &Path) -> bool {
    p.to_str().is_some_and(|t| t.bytes().all(|b| b.is_ascii_graphic() && !b"=\"\\'{}".contains(&b)))
}

/// `<name>-<16 lowercase hex>`, `<name>` of `[A-Za-z0-9_-]`, one byte or more.
fn unit_name(c: &str) -> bool {
    let Some((name, hash)) = c.rsplit_once('-') else { return false };
    !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && hash.len() == 16
        && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `U` for `out_dir`, or the reason it roots no script.
pub fn unit_dir(b: &Build, out_dir: &Path) -> Result<PathBuf, String> {
    let refused = || {
        format!("the root of a build script {}: not a unit directory (EPERM)", out_dir.display())
    };
    if !normal(out_dir) || !normal(b.target_dir) || out_dir.file_name() != Some("out".as_ref()) {
        return Err(refused());
    }
    let u = out_dir.parent().ok_or_else(refused)?;
    let rest = u.strip_prefix(b.target_dir).map_err(|_| refused())?;
    let parts: Vec<&str> = rest.iter().filter_map(|c| c.to_str()).collect();
    let shaped = match parts.as_slice() {
        ["release", "build", c] => unit_name(c),
        [t, "release", "build", c] => *t == b.triple && unit_name(c),
        _ => false,
    };
    if !shaped || parts.len() != rest.iter().count() {
        return Err(refused());
    }
    if !clean(u) {
        return Err(format!(
            "the root of a build script {}: a byte it may not hold (EINVAL)",
            u.display()
        ));
    }
    Ok(u.to_path_buf())
}

/// The program of the command outside `u`.
pub fn program_outside(u: &Path, program: &Path) -> Result<(), String> {
    if program.starts_with(u) || !program.is_absolute() {
        return Err(format!("{}: a build script inside its own root (EPERM)", program.display()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "unit_rule_tests.rs"]
mod tests;
