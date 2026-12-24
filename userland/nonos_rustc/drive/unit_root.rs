// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook cargo calls as the last thing before it starts a build script
//! (patch 0010; ADR 0006, side child page): the script is rooted at its
//! unit directory `U` (unit_rule.rs) below the target directory of the
//! build that holds the slot, with a copy of its sources in `U/pkg`
//! (unit_copy.rs), or the start is refused and the build fails. Every
//! check runs before anything is written; the kernel checks the root
//! again by the tool form.

use std::path::Path;

use cargo::CargoResult;
use cargo_util::ProcessBuilder;

use crate::cargo_rustc::{refused, utf8, RUSTC};
use crate::{unit_copy, unit_fresh, unit_plan, unit_rule};

pub fn root(cmd: &mut ProcessBuilder, out_dir: &Path, pkg_root: &Path) -> CargoResult<()> {
    let Some(rustc) = RUSTC.get() else {
        return refused("a build script with no build of this process (EPERM)");
    };
    let build = unit_rule::Build { target_dir: &rustc.target.dir, triple: &rustc.cfg.target };
    let u = unit_rule::unit_dir(&build, out_dir).or_else(|why| refused(&why))?;
    unit_rule::program_outside(&u, Path::new(cmd.get_program())).or_else(|why| refused(&why))?;
    unit_fresh::fresh(&u).or_else(|why| refused(&why))?;
    let mut vars = Vec::new();
    for (name, value) in cmd.get_envs() {
        vars.push((name.clone(), value.as_deref().map(utf8).transpose()?));
    }
    let plan = unit_plan::plan(&u, &vars).or_else(|why| refused(&why))?;
    unit_copy::copy(pkg_root, &u).or_else(|why| refused(&why))?;
    cmd.cwd(&plan.cwd);
    for (name, value) in plan.set {
        cmd.env(&name, value);
    }
    Ok(())
}
