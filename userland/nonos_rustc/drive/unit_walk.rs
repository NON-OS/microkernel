// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The sources of the package of a build script walked whole before the
//! copy writes a byte (unit_copy.rs; ADR 0006, side child page): no link
//! followed, every refusal found here, within the bounds of one copy.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn err(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// The bounds of one copy: entries, file bytes, levels of directories.
pub const MAX_ENTRIES: usize = 8192;
pub const MAX_BYTES: u64 = 64 << 20;
pub const MAX_DEPTH: usize = 32;

/// One entry of the sources, by its path below the package root; a file
/// with what the walk saw of it: device, inode and length.
pub enum Entry {
    Dir(PathBuf),
    File(PathBuf, (u64, u64, u64)),
}

/// The sources of one copy, walked whole before any write.
pub struct Walk<'a> {
    pub root: &'a Path,
    pub entries: Vec<Entry>,
    bytes: u64,
}

impl Walk<'_> {
    /// Every entry below `rel`, a directory at level `depth`.
    fn dir(&mut self, rel: &Path, depth: usize) -> Result<(), String> {
        let dir = self.root.join(rel);
        for e in fs::read_dir(&dir).map_err(|e| err(&dir, e))? {
            let (name, path) = e.map(|e| (e.file_name(), e.path())).map_err(|e| err(&dir, e))?;
            if name.to_str().is_none() {
                return Err(format!("{}: a name not UTF-8 (EINVAL)", path.display()));
            }
            let rel = rel.join(&name);
            let meta = fs::symlink_metadata(&path).map_err(|x| err(&path, x))?;
            let (ty, root) = (meta.file_type(), self.root.display());
            if ty.is_symlink() {
                return Err(format!(
                    "{}: a link in the sources of a build script (ELOOP)",
                    path.display()
                ));
            } else if ty.is_dir() {
                // A directory with a manifest is a package of its own.
                if fs::symlink_metadata(path.join("Cargo.toml")).is_ok() {
                    continue;
                }
                if depth > MAX_DEPTH {
                    return Err(format!("{}: past {MAX_DEPTH} levels (E2BIG)", path.display()));
                }
                self.entries.push(Entry::Dir(rel.clone()));
                let deeper = depth.checked_add(1).ok_or("a level past usize (E2BIG)")?;
                self.dir(&rel, deeper)?;
            } else if ty.is_file() {
                let total = self.bytes.checked_add(meta.len()).filter(|&b| b <= MAX_BYTES);
                self.bytes = total
                    .ok_or_else(|| format!("{root}: the sources past {MAX_BYTES} bytes (E2BIG)"))?;
                self.entries.push(Entry::File(rel, (meta.dev(), meta.ino(), meta.len())));
            } else {
                return Err(format!("{}: neither a file nor a directory (EPERM)", path.display()));
            }
            if self.entries.len() > MAX_ENTRIES {
                return Err(format!("{root}: the sources past {MAX_ENTRIES} entries (E2BIG)"));
            }
        }
        Ok(())
    }
}

/// The sources at `root`, walked whole.
pub fn walked(root: &Path) -> Result<Walk<'_>, String> {
    let mut walk = Walk { root, entries: Vec::new(), bytes: 0 };
    walk.dir(Path::new(""), 1)?;
    Ok(walk)
}
