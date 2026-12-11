// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The tree under a directory, as the sorted items of the packer.

use std::fs;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use nonos_pkg_drive::pack::{Item, Source};
use sha2::{Digest, Sha256};

/// Every entry under `root`, sorted by its path from `root`, bytewise.
pub fn items(root: &Path, sha256: bool) -> Result<Vec<(Vec<u8>, Item)>, String> {
    let mut out = Vec::new();
    walk(root, root, sha256, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn walk(root: &Path, dir: &Path, sha256: bool, out: &mut Vec<(Vec<u8>, Item)>) -> Result<(), String> {
    let err = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    for d in fs::read_dir(dir).map_err(|e| err(dir, e))? {
        let p = d.map_err(|e| err(dir, e))?.path();
        let meta = fs::symlink_metadata(&p).map_err(|e| err(&p, e))?;
        let rel = p.strip_prefix(root).map_err(|_| format!("{} is outside the tree", p.display()))?;
        let name = rel.as_os_str().as_bytes().to_vec();
        let mode = (meta.permissions().mode() & 0o7777) as u16;
        let t = meta.file_type();
        let item = if t.is_symlink() {
            let target = fs::read_link(&p).map_err(|e| err(&p, e))?;
            Item::Link { target: target.as_os_str().as_bytes().to_vec() }
        } else if t.is_dir() {
            walk(root, &p, sha256, out)?;
            Item::Dir { mode }
        } else if t.is_file() {
            let sum = if sha256 { Some(sum(&p).map_err(|e| err(&p, e))?) } else { None };
            Item::File { source: Source::Path(p.clone(), meta.len()), mode, sha256: sum }
        } else {
            return Err(format!("{}: neither a file, a directory nor a link", p.display()));
        };
        out.push((name, item));
    }
    Ok(())
}

pub fn sum(p: &Path) -> std::io::Result<[u8; 32]> {
    let mut f = fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(h.finalize().into());
        }
        h.update(&buf[..n]);
    }
}
