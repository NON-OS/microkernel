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
//! Pointing a remote-tracking ref at what a fetch found.

extern crate alloc;

use alloc::format;

use crate::oid::ObjectId;
use crate::storage::{Storage, StorageError};

use super::name::is_valid_ref_name;

/// Point `refs/remotes/<remote>/<branch>` at `id`.
///
/// Both names are checked before they are joined, and the remote must be one
/// component, so neither can steer the write outside `refs/remotes`.
pub fn update_remote_ref<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    remote: &str,
    branch: &str,
    id: &ObjectId,
) -> Result<(), StorageError> {
    if remote.contains('/') || !is_valid_ref_name(remote) || !is_valid_ref_name(branch) {
        return Err(StorageError::Io);
    }
    let path = format!("{git_dir}/refs/remotes/{remote}/{branch}");
    storage.write(&path, format!("{}\n", id.to_hex()).as_bytes())
}
