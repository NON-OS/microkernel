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
//! `pull --ff-only`: fetch the current branch, then move it forward.

use crate::refs::{read_head, Head};
use crate::repo::{fast_forward, Forwarded, RepoError};
use crate::storage::Storage;
use crate::transport::Transport;

use super::fetch_branch::{fetch_branch, Depth, Fetched};
use super::fetch_error::FetchError;

/// Fetch the branch `HEAD` is on from `remote`, then fast-forward it and the
/// work tree under `prefix` to what was fetched.
///
/// The remote branch is taken to have the same name as the local one; there
/// is no upstream configuration to read yet. A branch that has moved apart
/// from the remote is refused (`NotFastForward`), never merged: what was
/// fetched stays in `refs/remotes/<remote>/<branch>` for a merge to use.
pub fn pull_ff<T: Transport, S: Storage>(
    transport: &mut T,
    storage: &mut S,
    git_dir: &str,
    prefix: &str,
    remote: &str,
) -> Result<(Fetched, Forwarded), FetchError> {
    let branch = match read_head(storage, git_dir).ok_or(RepoError::NoHead)? {
        Head::Branch(name) => name,
        Head::Detached(_) => return Err(RepoError::Detached.into()),
    };
    let fetched = fetch_branch(transport, storage, git_dir, remote, &branch, Depth::Keep)?;
    let forwarded = fast_forward(storage, git_dir, prefix, &fetched.tip)?;
    Ok((fetched, forwarded))
}
