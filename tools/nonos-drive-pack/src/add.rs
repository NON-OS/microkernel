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

//! --add DEST=FILE: one host file put at DEST on the drive, beside the tree,
//! with every directory above it that the tree lacks. A DEST the tree
//! already holds is refused, never replaced.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use nonos_pkg_drive::pack::{Item, Source};

/// DEST and FILE from `DEST=FILE`; DEST is relative, with no empty, `.` or
/// `..` component.
pub fn parse(arg: &str) -> Result<(Vec<u8>, String), String> {
    let (dest, file) = arg.split_once('=').ok_or_else(|| format!("--add {arg}: not DEST=FILE"))?;
    let bad = dest.split('/').any(|c| c.is_empty() || c == "." || c == "..");
    if bad || file.is_empty() {
        return Err(format!("--add {arg}: DEST is a relative path with no empty, . or .. part"));
    }
    Ok((dest.as_bytes().to_vec(), file.to_string()))
}

/// `items` with each addition and its missing parents, sorted again.
pub fn add(items: &mut Vec<(Vec<u8>, Item)>, adds: &[(Vec<u8>, String)], sha256: bool) -> Result<(), String> {
    for (dest, file) in adds {
        if items.iter().any(|(p, _)| p == dest) {
            return Err(format!("--add {}: the tree already holds it", String::from_utf8_lossy(dest)));
        }
        let p = Path::new(file);
        let meta = fs::metadata(p).map_err(|e| format!("{file}: {e}"))?;
        if !meta.is_file() {
            return Err(format!("--add {file}: not a file"));
        }
        let sum = if sha256 { Some(crate::walk::sum(p).map_err(|e| format!("{file}: {e}"))?) } else { None };
        let mode = (meta.permissions().mode() & 0o7777) as u16;
        items.push((dest.clone(), Item::File { source: Source::Path(p.to_path_buf(), meta.len()), mode, sha256: sum }));
        let mut at = 0;
        while let Some(i) = dest[at..].iter().position(|&b| b == b'/') {
            let dir = dest[..at + i].to_vec();
            match items.iter().find(|(p, _)| *p == dir) {
                Some((_, Item::Dir { .. })) => {}
                Some(_) => return Err(format!("--add: {} is not a directory", String::from_utf8_lossy(&dir))),
                None => items.push((dir, Item::Dir { mode: 0o755 })),
            }
            at += i + 1;
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(())
}
