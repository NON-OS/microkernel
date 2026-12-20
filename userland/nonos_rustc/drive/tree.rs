// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tree removed by path, as cc-test removes its run
//! (`userland/nonos_llvm/cc/runner.c`), with no descriptor held across a
//! removal and no link followed, its error naming the path that stayed and
//! whether its listing or its removal failed.

use std::fs;
use std::path::{Path, PathBuf};

/// `dir` and everything below it removed, depth first.
///
/// # Errors
///
/// The first path that could not be listed or removed, which of the two,
/// and why.
pub fn remove(dir: &Path) -> Result<(), String> {
    let list = |p: &Path, e: std::io::Error| format!("{}: list: {e}", p.display());
    let gone = |p: &Path, e: std::io::Error| format!("{}: remove: {e}", p.display());
    let below: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| list(dir, e))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<_, _>>()
        .map_err(|e| list(dir, e))?;
    for path in below {
        if fs::symlink_metadata(&path).map_err(|e| list(&path, e))?.is_dir() {
            remove(&path)?;
        } else {
            fs::remove_file(&path).map_err(|e| gone(&path, e))?;
        }
    }
    fs::remove_dir(dir).map_err(|e| gone(dir, e))
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
