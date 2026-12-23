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

//! Which store writes the disk must put down in order. vfs keeps a file
//! by writing its payload first, then the table that names it, the
//! first sector of the table last. A disk with a write cache may put
//! those on the medium in any order, so a cut could leave a table
//! naming bytes that never landed. A write into the table is flushed
//! before it, so every payload it names is down first, and after it, so
//! it is down before whatever follows and before the keep is answered.

const STORE_BASE_LBA: u64 = 256;
const SECTOR: u64 = 512;
const HEADER_LEN: u64 = 32;
const ENTRY_LEN: u64 = 128;
const MAX_ENTRIES: u64 = 512;

/// The header and a full table, in whole sectors, as vfs lays it out.
pub const TABLE_SECTORS: u64 = (HEADER_LEN + ENTRY_LEN * MAX_ENTRIES).div_ceil(SECTOR);

/// Whether a write of `sectors` at `lba` puts down any sector of the table.
pub const fn in_table(lba: u64, sectors: u64) -> bool {
    sectors != 0
        && lba < STORE_BASE_LBA + TABLE_SECTORS
        && lba.saturating_add(sectors) > STORE_BASE_LBA
}
