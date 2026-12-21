// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A toolchain tree read from the build host: every directory and regular
//! file under its root, by relative path. A link, a device or a name that
//! is not UTF-8 refuses the tree, since a bundle holds none of them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use nonos_toolchain_bundle::{Kind, Mode};

use crate::error::PackError;

/// One thing the tree holds, owned until the bundle is written.
pub struct Leaf {
    pub path: String,
    pub kind: Kind,
    pub mode: Mode,
    pub bytes: Vec<u8>,
}

/// Every directory and file under `root`, in no set order.
///
/// # Errors
///
/// `PackError::Unpackable` naming the first path a bundle cannot hold, or
/// `PackError::Io` for a read that failed.
pub fn read(root: &Path) -> Result<Vec<Leaf>, PackError> {
    let mut leaves = Vec::new();
    let mut pending = vec![String::new()];
    while let Some(dir) = pending.pop() {
        let full = root.join(&dir);
        for entry in fs::read_dir(&full).map_err(|e| PackError::io(&full, &e))? {
            let entry = entry.map_err(|e| PackError::io(&full, &e))?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(|| PackError::unpackable(&entry.path(), "name"))?;
            let path = if dir.is_empty() { name.to_owned() } else { format!("{dir}/{name}") };
            let kind = entry.file_type().map_err(|e| PackError::io(&entry.path(), &e))?;
            if kind.is_dir() {
                leaves.push(Leaf {
                    path: path.clone(),
                    kind: Kind::Directory,
                    mode: Mode::Directory,
                    bytes: Vec::new(),
                });
                pending.push(path);
            } else if kind.is_file() {
                let meta = entry.metadata().map_err(|e| PackError::io(&entry.path(), &e))?;
                let run = meta.permissions().mode() & 0o111 != 0;
                let bytes = fs::read(entry.path()).map_err(|e| PackError::io(&entry.path(), &e))?;
                let mode = if run { Mode::Program } else { Mode::Data };
                leaves.push(Leaf { path, kind: Kind::File, mode, bytes });
            } else {
                let what = if kind.is_symlink() { "link" } else { "not a file" };
                return Err(PackError::unpackable(&entry.path(), what));
            }
        }
    }
    Ok(leaves)
}
