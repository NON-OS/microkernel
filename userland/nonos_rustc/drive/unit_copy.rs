// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The sources of the package of a build script copied into its unit
//! directory, `U/pkg` (ADR 0006, side child page), which the script reads
//! in place of a root under the tool. The sources are walked whole first
//! (unit_walk.rs), so a refused walk leaves no `U/pkg`; each file is then
//! held to what the walk saw of it.

use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use crate::unit_walk::{walked, Entry, Walk};

// O_NOFOLLOW and ELOOP of x86_64 Linux and musl: no libc crate is
// linked here, and on another arch 0o400000 means another flag.
#[cfg(not(target_arch = "x86_64"))]
compile_error!("O_NOFOLLOW and ELOOP are the x86_64 values");
const O_NOFOLLOW: i32 = 0o400000;
const ELOOP: i32 = 40;

fn err(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// `from` opened as the file the walk saw: on Linux no link at its last
/// component, and by fstat of the handle the same device, inode and
/// length. The NONOS libc ignores O_NOFOLLOW on a read open and its fstat
/// is a stat by path, so there one swap is caught, not two; the sources
/// hold only because no other process writes `<run>/tool`.
fn opened(from: &Path, seen: (u64, u64, u64)) -> Result<fs::File, String> {
    let file = fs::OpenOptions::new().read(true).custom_flags(O_NOFOLLOW).open(from);
    let file = file.map_err(|e| match e.raw_os_error() {
        Some(ELOOP) => {
            format!("{}: a link in the sources of a build script (ELOOP)", from.display())
        }
        _ => err(from, e),
    })?;
    let meta = file.metadata().map_err(|e| err(from, e))?;
    if !meta.is_file() || (meta.dev(), meta.ino(), meta.len()) != seen {
        return Err(format!("{}: not the file of the walk (EPERM)", from.display()));
    }
    Ok(file)
}

/// The sources at `root` copied to `u/pkg`, made by one exclusive mkdir.
pub fn copy(root: &Path, u: &Path) -> Result<PathBuf, String> {
    write(&walked(root)?, u)
}

fn write(walk: &Walk, u: &Path) -> Result<PathBuf, String> {
    let (root, pkg) = (walk.root, u.join("pkg"));
    let mkdir = |p: &Path| fs::DirBuilder::new().mode(0o700).create(p).map_err(|e| err(p, e));
    mkdir(&pkg)?;
    for entry in &walk.entries {
        match entry {
            Entry::Dir(rel) => mkdir(&pkg.join(rel))?,
            Entry::File(rel, seen) => {
                let (from, to) = (root.join(rel), pkg.join(rel));
                let mut src = opened(&from, *seen)?.take(seen.2);
                let mut dst =
                    fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&to);
                let dst = dst.as_mut().map_err(|e| format!("{}: {e}", to.display()))?;
                io::copy(&mut src, dst).and_then(|_| dst.flush()).map_err(|e| err(&to, e))?;
            }
        }
    }
    Ok(pkg)
}

#[cfg(test)]
#[path = "unit_copy_tests.rs"]
mod tests;
