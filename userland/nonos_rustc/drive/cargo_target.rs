// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The target directory of a cargo build (ADR 0006, side child page):
//! `<run>/child/cargo/<name>`, below the child tree of the run, so cargo
//! makes each unit directory a build script is rooted at where the kernel
//! admits a root (unit_root.rs). Made by one exclusive mkdir: no build
//! reuses one, so cargo takes no script as fresh and reads no file a
//! script could have left.

use std::path::{Path, PathBuf};

use crate::unit_rule::{clean, normal};

/// Where a build named `name` puts what it makes, in the run of `work`.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub run: PathBuf,
    pub dir: PathBuf,
}

/// The run of the work directory `work` (absolute, `<run>/tool`) and the
/// target directory of `name` in it, both normal and clean, else EPERM.
pub fn place(work: &Path, name: &str) -> Result<Target, String> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err(format!("{name}: not the name of a cargo build (EPERM)"));
    }
    let tool = work.file_name() == Some("tool".as_ref());
    let run = work.parent().filter(|run| tool && normal(run) && clean(run) && normal(work));
    let run =
        run.ok_or_else(|| format!("{}: not a work directory of a run (EPERM)", work.display()))?;
    let dir = run.join("child/cargo").join(name);
    Ok(Target { run: run.to_path_buf(), dir })
}

/// The target directory of `t` made, by one exclusive mkdir.
pub fn make(t: &Target) -> Result<(), String> {
    let parent = t.run.join("child/cargo");
    std::fs::create_dir_all(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    std::fs::create_dir(&t.dir).map_err(|e| format!("{}: {e}", t.dir.display()))
}

/// The command-line configuration of the build: the build directory held
/// to the target directory, where a configuration of the crate is read
/// below it.
pub fn pin(dir: &Path) -> String {
    format!("build.build-dir='{}'", dir.display())
}

#[cfg(test)]
#[path = "cargo_target_tests.rs"]
mod tests;
