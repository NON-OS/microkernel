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
//! `MERGE_HEAD` and `MERGE_MSG`: what a merge stopped for conflicts leaves.

extern crate alloc;

use alloc::format;

use crate::oid::ObjectId;
use crate::storage::{Storage, StorageError};

use super::super::error::RepoError;

/// The other side of a merge in progress, or None when none is.
pub fn read_merge_head<S: Storage>(
    storage: &S,
    git_dir: &str,
) -> Result<Option<ObjectId>, RepoError> {
    match storage.read(&format!("{git_dir}/MERGE_HEAD")) {
        Ok(body) => {
            let line = body.split(|b| *b == b'\n').next().unwrap_or(&[]);
            let id = core::str::from_utf8(line).ok().and_then(ObjectId::from_hex);
            // A MERGE_HEAD that names nothing is damage, not "no merge".
            id.map(Some).ok_or(RepoError::NoHead)
        }
        Err(StorageError::NotFound) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Record a merge left for the person to finish.
pub fn write_merge_state<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    other: &ObjectId,
    message: &str,
) -> Result<(), RepoError> {
    storage.write(&format!("{git_dir}/MERGE_HEAD"), format!("{}\n", other.to_hex()).as_bytes())?;
    storage.write(&format!("{git_dir}/MERGE_MSG"), message.as_bytes())?;
    storage.write(&format!("{git_dir}/MERGE_MODE"), b"")?;
    Ok(())
}

/// Forget a merge in progress: after its commit, or when it is aborted.
pub fn clear_merge_state<S: Storage>(storage: &mut S, git_dir: &str) -> Result<(), RepoError> {
    for name in ["MERGE_HEAD", "MERGE_MSG", "MERGE_MODE"] {
        match storage.remove_file(&format!("{git_dir}/{name}")) {
            Ok(()) | Err(StorageError::NotFound) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
