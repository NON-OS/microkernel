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
//! `.git/shallow`: the commits a repository's history is cut at.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::oid::ObjectId;
use crate::storage::{Storage, StorageError};

use super::super::error::RepoError;

/// The commits listed in `.git/shallow`, or none when there is no file.
///
/// A line that is not one hex id fails the read. These are told to a server
/// as the edge of what is here, and a misread edge would have the server
/// assume parents that are not present.
pub fn read_shallow<S: Storage>(storage: &S, git_dir: &str) -> Result<Vec<ObjectId>, RepoError> {
    let body = match storage.read(&format!("{git_dir}/shallow")) {
        Ok(body) => body,
        Err(StorageError::NotFound) => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut out = Vec::new();
    for line in body.split(|b| *b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let id = core::str::from_utf8(line)
            .ok()
            .and_then(ObjectId::from_hex)
            .ok_or(RepoError::ShallowFile)?;
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

/// The shallow list after a fetch: what was here, plus the server's new
/// `shallow` commits, less its `unshallow` ones. Sorted, as git writes it.
pub fn next_shallow(
    current: &[ObjectId],
    added: &[ObjectId],
    removed: &[ObjectId],
) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    for id in current.iter().chain(added) {
        if !removed.contains(id) && !out.contains(id) {
            out.push(*id);
        }
    }
    out.sort();
    out
}

/// Write the list, or remove the file when the list is empty. An empty file
/// would still mark the repository shallow to git, which tests for the file.
pub fn write_shallow<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    ids: &[ObjectId],
) -> Result<(), RepoError> {
    let path = format!("{git_dir}/shallow");
    if ids.is_empty() {
        return match storage.remove_file(&path) {
            Ok(()) | Err(StorageError::NotFound) => Ok(()),
            Err(e) => Err(e.into()),
        };
    }
    let mut body = String::new();
    for id in ids {
        body.push_str(&id.to_hex());
        body.push('\n');
    }
    storage.write(&path, body.as_bytes())?;
    Ok(())
}
