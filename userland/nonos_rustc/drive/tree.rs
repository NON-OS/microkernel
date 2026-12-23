// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A tree removed by path, as cc-test removes its run
//! (`userland/nonos_llvm/cc/tree.c`), with no descriptor held across a
//! removal and no link followed, its error naming the path that stayed and
//! whether its listing or its removal failed. `NotFound` of an entry below
//! the tree is that entry gone: once a child ends, the store may drop a link
//! it made at any time, between the listing and the stat or the removal
//! (ADR 0006, links bounds, run end). The tree itself is never taken as gone.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// `dir` and everything below it removed, depth first.
///
/// # Errors
///
/// The first path that could not be listed or removed, which of the two,
/// and why.
pub fn remove(dir: &Path) -> Result<(), String> {
    remove_in(dir, false)
}

// `below` when `dir` is an entry of the tree, so its `NotFound` is a drop.
fn remove_in(dir: &Path, below: bool) -> Result<(), String> {
    let list = |p: &Path, e: io::Error| format!("{}: list: {e}", p.display());
    let gone = |p: &Path, e: io::Error| format!("{}: remove: {e}", p.display());
    let dropped = |e: &io::Error| e.kind() == io::ErrorKind::NotFound;
    let entries = match fs::read_dir(dir).and_then(|rd| {
        rd.map(|entry| entry.map(|e| e.path())).collect::<io::Result<Vec<PathBuf>>>()
    }) {
        Ok(entries) => entries,
        Err(e) if below && dropped(&e) => return Ok(()),
        Err(e) => return Err(list(dir, e)),
    };
    for path in entries {
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => remove_in(&path, true)?,
            Ok(_) => match fs::remove_file(&path) {
                Err(e) if !dropped(&e) => return Err(gone(&path, e)),
                Ok(()) | Err(_) => {}
            },
            Err(e) if dropped(&e) => {}
            Err(e) => return Err(list(&path, e)),
        }
    }
    match fs::remove_dir(dir) {
        Err(e) if !(below && dropped(&e)) => Err(gone(dir, e)),
        Ok(()) | Err(_) => Ok(()),
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
