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

//! Replacing a payload, of the same length or another, without a window in
//! which a crash leaves the table lying.
//!
//! The appender writes a name once. That is right for capsule images and
//! wrong for the one kind of file a running system rewrites: a record it keeps
//! for itself, such as the wallet's sealed vault, whose second write used to be
//! refused.
//!
//! Overwriting in place cannot be made safe: whichever of payload and digest
//! is written first, a crash between them leaves the other stale, and the
//! next boot authenticates bytes the digest does not describe. So the new
//! payload goes to a free extent first, where nothing points at it, and then
//! the table entry is repointed, resized and re-digested in one sector
//! write. Before that write the old record is whole; after it the new one
//! is. The extent the record left behind is then zeroed, and free for the
//! next replacement.
//!
//! A record of another length used to be refused, so a keeper whose record
//! grew or shrank was never kept again. Its length shares the sector of its
//! offset and digest, so it is rewritten with them; what may be replaced at
//! all stays in `store_rules`.

use alloc::vec::Vec;

use nonos_disk_map::digest16;

use super::error::BlkError;
use super::store_entry::patch_entry;
use super::store_free::free_extent;
use super::store_rules::permitted;
use super::store_toc::{room_for, TocEntry};
use super::store_write::{commit_entry, write_payload};

/// Replace entry `index` of `entries` with `data`, of any length the budget
/// holds once the old payload is no longer counted. `floor` is the first byte after the reserved table region and
/// `capacity_bytes` the device's size, both bounds on where the payload may go.
/// The table is patched at the entry's own slot, which is not its place in
/// `entries` when a damaged descriptor before it was left out.
pub fn replace(
    toc: &[u8],
    index: usize,
    entries: &[TocEntry],
    floor: u64,
    capacity_bytes: u64,
    data: &[u8],
) -> Result<(), BlkError> {
    let entry = entries.get(index).ok_or(BlkError::BadContainer)?;
    permitted(&entry.name, data.len())?;
    /*
     * The old extent is zeroed once nothing names it, so a boot loads the new
     * bytes in place of the old: the budget is what every other entry leaves.
     */
    let others: Vec<TocEntry> =
        entries.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, e)| e.clone()).collect();
    if data.len() as u64 > room_for(&others, &entry.name) {
        return Err(BlkError::NoSpace);
    }
    let at = free_extent(entries, floor, data.len() as u64);
    if at.saturating_add(data.len() as u64) > capacity_bytes {
        return Err(BlkError::NoSpace);
    }
    write_payload(at, data)?;
    let region = patch_entry(toc, entry.slot, at, data.len() as u64, &digest16(data))?;
    commit_entry(&region, entry.slot)?;
    /*
     * Nothing points at the old extent now: zeroing it cannot leave the table
     * lying. The replacement is done whatever the zeroing answers, so a
     * failed one is noted for the next write (store_leftover.rs).
     */
    if write_payload(entry.offset, &alloc::vec![0u8; entry.len as usize]).is_err() {
        super::store_leftover::record(entry.offset, entry.len);
    }
    Ok(())
}
