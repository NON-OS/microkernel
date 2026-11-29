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

use super::types::{File, Store};
use crate::store::owned::hidden;

impl Store {
    /// The nodes a walk that starts at `within` may count, sort, cap or
    /// show: every node when `within` is itself in a guarded tree, which the
    /// request gate admits only from a ForeignExec holder, or in an owned
    /// tree, which it admits only from that tree's owner; otherwise every
    /// node outside the guarded and owned trees (owned.rs).
    ///
    /// Every answer that covers more than the one path a request names (a
    /// listing, a search, a directory total) walks this and not `files`.
    /// The guarded nodes are then gone before any count, sort or cap is
    /// taken. Filtered afterwards, a capped search answered whether a guarded
    /// file matched (NKA-2026-015) and a root total summed the guarded trees
    /// (NKA-2026-049).
    pub(super) fn shown<'a>(&'a self, within: &str) -> impl Iterator<Item = &'a File> + 'a {
        let inside = hidden(within);
        self.files.iter().filter(move |f| inside || !hidden(&f.name))
    }
}
