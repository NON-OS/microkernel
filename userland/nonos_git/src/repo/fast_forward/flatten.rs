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
//! A tree as the flat list of paths an index holds.

extern crate alloc;

use alloc::format;
use alloc::vec::Vec;

use crate::index::IndexEntry;
use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::storage::Storage;
use crate::tree::{parse, Mode};

use super::super::error::RepoError;

/// How deep trees may nest. Git's own limit on path components is far
/// below what a 4096-byte path could hold; this bounds the recursion.
const MAX_DEPTH: usize = 256;

/// Every file under `root`, as index entries with sizes left at zero, in
/// the index's order (bytewise by full path). A submodule is an entry too,
/// mode 160000 naming its commit, as the index records it: leaving it out
/// would have the next commit drop the submodule.
pub fn flatten<S: Storage>(
    storage: &S,
    git_dir: &str,
    root: &ObjectId,
) -> Result<Vec<IndexEntry>, RepoError> {
    let mut out = Vec::new();
    walk(storage, git_dir, root, "", 0, &mut out)?;
    out.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    Ok(out)
}

fn walk<S: Storage>(
    storage: &S,
    git_dir: &str,
    tree: &ObjectId,
    prefix: &str,
    depth: usize,
    out: &mut Vec<IndexEntry>,
) -> Result<(), RepoError> {
    if depth > MAX_DEPTH {
        return Err(RepoError::WrongKind);
    }
    let (kind, content) = read_object(storage, git_dir, tree)?;
    if kind != ObjectKind::Tree {
        return Err(RepoError::WrongKind);
    }
    for entry in parse(&content)? {
        let path = format!("{prefix}{}", entry.name);
        match entry.mode {
            Mode::Directory => {
                walk(storage, git_dir, &entry.id, &format!("{path}/"), depth + 1, out)?
            }
            mode => out.push(IndexEntry { path, mode, id: entry.id, size: 0, stage: 0 }),
        }
    }
    Ok(())
}
