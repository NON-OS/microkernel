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

//! The rollback index the loader accepted on this boot, handed over as one
//! module record (NKA-2026-006). The volume service keeps the highest such
//! index in the data volume's floor shadow. Matches the loader's
//! `RollbackRecord` (nonos-bootloader/src/handoff/types/rollback.rs) byte
//! for byte.

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RollbackRecord {
    /// The signed rollback index of the kernel the loader verified.
    pub index: u64,
}

pub const ROLLBACK_LEN: usize = 8;
pub const MODULE_KIND_ROLLBACK: u32 = 9;

const _: () = assert!(core::mem::size_of::<RollbackRecord>() == ROLLBACK_LEN);
