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

//! The walk from a root down to the last-level table, the one that holds an
//! the 4 KiB leaf of the address, for every walker here that writes or clears a leaf.
//! Only a present entry that points at another table is followed. An entry
//! at level 3 or 2 may instead map a block (a 1 GiB or 2 MiB leaf, as the
//! loader builds its low identity map): it already maps the address, and
//! reading its frame as a table would take memory that is not a table for
//! entries, then write a leaf into it or clear one there.

use crate::arch::paging::descriptor;
use crate::memory::paging::entry_store::store;

/// Entries in one table.
pub(super) const ENTRIES: usize = 512;

/// The page tables a walk reads and grows, each named by physical address.
///
/// # Safety
///
/// `table(pa)` must give the one table at `pa`, borrowed by nothing else,
/// for every `pa` a walk passes it: the root the walk was given, a frame
/// `fresh` returned, or the address in a present entry, not a block, of a
/// table it gave. `fresh` returns a zeroed frame no table names yet.
pub(super) unsafe trait Tables {
    fn table(&mut self, pa: u64) -> &mut [u64; ENTRIES];
    fn fresh(&mut self) -> Option<u64>;
}

/// Why a walk stopped short of the last-level table. Levels count down
/// from 4 (the root) to 2 (the table whose entry names the last one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    /// The entry at this level is absent and the walk does not grow.
    Absent(u8),
    /// The entry at this level (3 or 2) maps a block.
    Block(u8),
    /// A table was owed and no frame was left for it.
    NoFrame,
}

/// The index of `va` in a table at `level`.
const fn index(va: u64, level: u8) -> usize {
    ((va >> (12 + 9 * (level as u64 - 1))) & 0x1FF) as usize
}

/// The physical address of the last-level table for `va` under `root`.
/// With `grow`, an absent entry gets a fresh table, open to user access at
/// these levels since the leaf decides; nothing is written when the walk
/// stops at a block.
pub(super) fn last_table<T: Tables>(
    t: &mut T,
    root: u64,
    va: u64,
    grow: bool,
) -> Result<u64, Stop> {
    let mut pa = root;
    let mut level = 4u8;
    while level > 1 {
        let i = index(va, level);
        let e = t.table(pa)[i];
        pa = if !descriptor::is_present(e) {
            if !grow {
                return Err(Stop::Absent(level));
            }
            let new = t.fresh().ok_or(Stop::NoFrame)?;
            store(&mut t.table(pa)[i], descriptor::table(new, true));
            new
        } else if level < 4 && descriptor::is_block(e) {
            return Err(Stop::Block(level));
        } else {
            descriptor::address(e)
        };
        level -= 1;
    }
    Ok(pa)
}
