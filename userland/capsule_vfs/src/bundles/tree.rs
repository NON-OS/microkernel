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

//! A path inside a mounted bundle: found in its own table, a part entry
//! aside, or in the table of one of its parts. The mount checked that two
//! trees meet only where both hold a directory, so the first found is the
//! only one, and part entries are never served as nodes.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{Index, Kind, Mode, Name};

use super::shelf::{Slot, State};
use crate::store::StoreError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Node {
    Dir,
    /// A file whose bytes are `len` from `offset` of the body of `from`.
    File {
        from: usize,
        offset: u64,
        len: u64,
        mode: Mode,
    },
}

impl State {
    /// The mounted bundle named `name` and the node at `path` inside it.
    pub(super) fn node(&mut self, name: &Name, path: &str) -> Result<(usize, Node), StoreError> {
        let i = self.index_of(name)?;
        self.mount(i)?;
        if path.is_empty() {
            return Ok((i, Node::Dir));
        }
        for (from, index) in self.trees(i)? {
            let Some(e) = index.find(path) else { continue };
            let node = match e.kind {
                Kind::Directory => Node::Dir,
                Kind::File => Node::File { from, offset: e.offset, len: e.len, mode: e.mode },
                Kind::Part => continue,
            };
            return Ok((i, node));
        }
        Err(StoreError::NotFound)
    }

    /// The tables of mounted bundle `i` and of its parts, its own first;
    /// EIO when any is no longer mounted, so none is served without them.
    pub(super) fn trees(&self, i: usize) -> Result<Vec<(usize, Index<'_>)>, StoreError> {
        let table = |j: usize| match self.slots.get(j) {
            Some(Slot::Mounted(m)) => Ok((j, m.table.index())),
            Some(Slot::Waiting { .. } | Slot::Unmounted { .. } | Slot::Refused) | None => {
                Err(StoreError::Io)
            }
        };
        let Some(Slot::Mounted(m)) = self.slots.get(i) else { return Err(StoreError::Io) };
        core::iter::once(i).chain(m.parts.iter().copied()).map(table).collect()
    }
}
