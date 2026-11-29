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
//! `git merge --abort`: putting the branch's own state back.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::index::IndexEntry;
use crate::object::ObjectKind;
use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::refs::resolve_head;
use crate::storage::{Storage, StorageError};
use crate::tree::Mode;

use super::super::error::RepoError;
use super::super::fast_forward::flatten;
use super::super::read_index::read_index;
use super::super::write_index::write_index;
use super::state::{clear_merge_state, read_merge_head};

/// Undo a merge that stopped for conflicts: every path the index names, at
/// any stage, or `HEAD` has, is put back as `HEAD` has it (or removed when
/// `HEAD` has none), the index becomes `HEAD`'s, and the merge state goes.
/// Edits made to those paths since the merge are lost, as with git's
/// `merge --abort`; other files are not touched. `NoHead` when no merge is
/// in progress.
pub fn abort_merge<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
) -> Result<usize, RepoError> {
    if read_merge_head(storage, git_dir)?.is_none() {
        return Err(RepoError::NoHead);
    }
    let head = resolve_head(storage, git_dir).ok_or(RepoError::NoHead)?;
    let (kind, body) = read_object(storage, git_dir, &head)?;
    if kind != ObjectKind::Commit {
        return Err(RepoError::WrongKind);
    }
    let tree = crate::commit::parse(&body)?.tree;
    let touched = reset_to(storage, git_dir, prefix, &tree)?;
    clear_merge_state(storage, git_dir)?;
    Ok(touched)
}

/// Put every path the index names, at any stage, or `tree` has, back as
/// `tree` has it (or remove it when `tree` has none), and make the index
/// `tree`'s. Edits to those paths are lost; other files are not touched.
/// Answers how many files were written or removed.
pub(in crate::repo) fn reset_to<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    tree: &ObjectId,
) -> Result<usize, RepoError> {
    let wanted = flatten(storage, git_dir, tree)?;
    let staged = read_index(storage, git_dir)?;
    let mut paths: Vec<String> = staged.iter().chain(&wanted).map(|e| e.path.clone()).collect();
    paths.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    paths.dedup();
    let mut index: Vec<IndexEntry> = Vec::with_capacity(wanted.len());
    let mut touched = 0usize;
    for path in paths {
        let full = format!("{prefix}{path}");
        let want = wanted
            .binary_search_by(|e| e.path.as_bytes().cmp(path.as_bytes()))
            .ok()
            .map(|i| &wanted[i]);
        match want {
            Some(e) if e.mode == Mode::Submodule => index.push(e.clone()),
            Some(e) => {
                let (kind, content) = read_object(storage, git_dir, &e.id)?;
                if kind != ObjectKind::Blob {
                    return Err(RepoError::WrongKind);
                }
                if storage.read(&full).ok().as_deref() != Some(&content[..]) {
                    storage.write(&full, &content)?;
                    touched += 1;
                }
                storage.set_executable(&full, e.mode == Mode::Executable)?;
                let size = content.len().min(u32::MAX as usize) as u32;
                index.push(IndexEntry { size, ..e.clone() });
            }
            None => match storage.remove_file(&full) {
                Ok(()) => touched += 1,
                Err(StorageError::NotFound) => {}
                Err(e) => return Err(e.into()),
            },
        }
    }
    write_index(storage, git_dir, &index)?;
    Ok(touched)
}
