// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the command of a build script starts with in its unit directory
//! `U` (ADR 0006, side child page): the working directory and manifest of
//! the copy `U/pkg`, and the root `U`, once `OUT_DIR` is `U/out` and no
//! value cargo hands from another package names a path outside `U`. Pure:
//! the variables in, a refusal with its errno or the plan out (unit_root.rs
//! applies it).

use std::path::{Path, PathBuf};

use crate::unit_rule::normal;

/// What the command of a script is set to: its working directory and the
/// variables set on it.
#[derive(Debug, PartialEq)]
pub struct Plan {
    pub cwd: PathBuf,
    pub set: Vec<(String, String)>,
}

/// A value of `DEP_*` or `CARGO_DEP_*` that names a path the script could
/// not reach: one with `..`, or an absolute one not normal or outside `u`.
/// The root the kernel holds is the boundary; this refuses early, plainly.
fn outside(u: &Path, v: &str) -> bool {
    v.split('/').any(|c| c == "..")
        || (v.starts_with('/') && !(normal(Path::new(v)) && Path::new(v).starts_with(u)))
}

/// The plan for `u` given the variables cargo set (`vars`, a value None
/// when cargo removes it): `OUT_DIR` must be `u/out`, and no value cargo
/// hands from another package may name a path outside `u`.
pub fn plan(u: &Path, vars: &[(String, Option<String>)]) -> Result<Plan, String> {
    let out = u.join("out");
    let out_dir = vars.iter().find(|(n, _)| n == "OUT_DIR").and_then(|(_, v)| v.as_deref());
    if out_dir.map(Path::new) != Some(out.as_path()) {
        return Err(format!("OUT_DIR of a build script is not {} (EPERM)", out.display()));
    }
    for (name, value) in vars {
        let handed = name.starts_with("DEP_") || name.starts_with("CARGO_DEP_");
        if handed && value.as_deref().is_some_and(|v| outside(u, v)) {
            return Err(format!("{name}: a path outside the root of the build script (EPERM)"));
        }
    }
    let pkg = u.join("pkg");
    let text =
        |p: &Path| p.to_str().map(str::to_string).ok_or("a root not UTF-8 (EINVAL)".to_string());
    let set = vec![
        ("CARGO_MANIFEST_DIR".to_string(), text(&pkg)?),
        ("CARGO_MANIFEST_PATH".to_string(), text(&pkg.join("Cargo.toml"))?),
        ("NONOS_FILE_ROOT".to_string(), text(u)?),
    ];
    Ok(Plan { cwd: pkg, set })
}

#[cfg(test)]
#[path = "unit_plan_tests.rs"]
mod tests;
