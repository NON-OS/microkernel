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

//! The release's approvals of the rollback floor's writes, which the loader
//! read from `EFI/nonos/floor.approval` and hands over as a module of kind
//! `MODULE_KIND_FLOOR_APPROVAL` (nonos-bootloader/src/handoff/types/
//! floor_approval.rs). The kernel only serves them to an installer, which
//! writes them to the disk it installs (NKA-2026-006).

pub const MODULE_KIND_FLOOR_APPROVAL: u32 = 10;
/// `NONOSFA1` or `NONOSFD1`, then at most 32 entries of 100 bytes.
const MAGIC_LEN: u64 = 8;
const ENTRY_LEN: u64 = 100;
const ENTRIES_MAX: u64 = 32;

/// Whether a module of `size` bytes has the approvals file's shape.
pub fn floor_approval_shaped(size: u64) -> bool {
    size >= MAGIC_LEN && size <= MAGIC_LEN + ENTRIES_MAX * ENTRY_LEN && (size - MAGIC_LEN) % ENTRY_LEN == 0
}
