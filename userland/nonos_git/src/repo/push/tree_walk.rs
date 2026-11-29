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
//! Everything reachable from one tree.

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::storage::Storage;
use crate::tree::{parse, Mode};

use super::super::error::RepoError;

/// One object a push sends, with the object a delta for it would be made
/// against: the one at the same path in the parent commit's tree.
pub(super) struct Outgoing {
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub content: Vec<u8>,
    pub base: Option<ObjectId>,
}

/// Add the tree `root` and everything under it to `out`, skipping ids already
/// in `seen`. `old` is the tree at the same path in the parent commit, whose
/// entries name each object's delta base. Submodules are commits in another
/// repository, so they are not followed.
pub(super) fn collect<S: Storage>(
    storage: &S,
    git_dir: &str,
    root: &ObjectId,
    old: Option<ObjectId>,
    seen: &mut BTreeSet<ObjectId>,
    out: &mut Vec<Outgoing>,
) -> Result<(), RepoError> {
    if !seen.insert(*root) {
        return Ok(());
    }
    let (kind, content) = read_object(storage, git_dir, root)?;
    if kind != ObjectKind::Tree {
        return Err(RepoError::WrongKind);
    }
    let entries = parse(&content)?;
    // The parent's entries, when it has a tree here; a parent object that
    // cannot be read only costs the delta.
    let before = match old {
        Some(id) => match read_object(storage, git_dir, &id) {
            Ok((ObjectKind::Tree, body)) => parse(&body).unwrap_or_default(),
            _ => Vec::new(),
        },
        None => Vec::new(),
    };
    out.push(Outgoing { id: *root, kind: ObjectKind::Tree, content, base: old });

    for entry in &entries {
        let was = before.iter().find(|e| e.name == entry.name);
        match entry.mode {
            Mode::Directory => {
                let old = was.filter(|w| w.mode == Mode::Directory).map(|w| w.id);
                collect(storage, git_dir, &entry.id, old, seen, out)?
            }
            Mode::Submodule => {}
            _ => {
                if seen.insert(entry.id) {
                    let (blob, data) = read_object(storage, git_dir, &entry.id)?;
                    if blob != ObjectKind::Blob {
                        return Err(RepoError::WrongKind);
                    }
                    let base = was
                        .filter(|w| !matches!(w.mode, Mode::Directory | Mode::Submodule))
                        .map(|w| w.id);
                    out.push(Outgoing {
                        id: entry.id,
                        kind: ObjectKind::Blob,
                        content: data,
                        base,
                    });
                }
            }
        }
    }
    Ok(())
}

/// Add the tree `root` and every tree and blob id under it to `seen`,
/// reading trees only: what the receiver already has, so `collect` passes
/// it over.
pub(super) fn mark<S: Storage>(
    storage: &S,
    git_dir: &str,
    root: &ObjectId,
    seen: &mut BTreeSet<ObjectId>,
) -> Result<(), RepoError> {
    if !seen.insert(*root) {
        return Ok(());
    }
    let (kind, content) = read_object(storage, git_dir, root)?;
    if kind != ObjectKind::Tree {
        return Err(RepoError::WrongKind);
    }
    for entry in parse(&content)? {
        match entry.mode {
            Mode::Directory => mark(storage, git_dir, &entry.id, seen)?,
            Mode::Submodule => {}
            _ => {
                seen.insert(entry.id);
            }
        }
    }
    Ok(())
}
