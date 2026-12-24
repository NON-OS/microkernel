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

//! The times of a link itself, as utimensat(2) with AT_SYMLINK_NOFOLLOW
//! sets them: set by any process the rule of use admits to the link
//! (rooted/stamp.rs `may_use`: its unrooted maker, or any caller held
//! exactly to its stamp), never by one that may only look at it. Reads
//! leave them as they are, so a readlink or a stat writes nothing.

use super::super::caller_root::CallerRoot;
use super::super::types::{Store, StoreError, StoreResult};

impl Store {
    /// Set the access and modification times of the link at `path`, each
    /// left as it is when None, for `caller` with `root`: the answer of the
    /// request, checked here again whatever the walk asked. ENOENT for no
    /// link there, EACCES for a caller the rule of use refuses.
    pub fn set_link_times(
        &mut self,
        path: &str,
        caller: u32,
        root: &CallerRoot,
        accessed: Option<u64>,
        modified: Option<u64>,
    ) -> StoreResult<()> {
        let link = self.links.get_mut(path).ok_or(StoreError::NotFound)?;
        if !root.may_use(link.stamp.as_ref(), link.owner, caller) {
            return Err(StoreError::AccessDenied);
        }
        link.accessed = accessed.unwrap_or(link.accessed);
        link.modified = modified.unwrap_or(link.modified);
        Ok(())
    }
}
