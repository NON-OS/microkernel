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

//! Where on the kept disk a write may land: wholly inside the store, the plan
//! or the data partition. Pure, so the host proofs and Kani hold it. The
//! sectors are the 512-byte sectors of `write`.

use super::tools_write::SECTOR;

/// A partition: its first sector and how many it has.
pub(crate) type Part = (u64, u64);

/// Whether a write of `bytes` at sector `lba` stays inside one of `store`,
/// `plan` and `data`. A write of no bytes counts as one sector, and a sum
/// past 64 bits is inside nothing.
///
/// A disk whose table names no data partition keeps its volume where its plan
/// says, and the read of the plan checks that range against the disk
/// (plan_read.rs), so the partitions cannot bound a write there.
pub(crate) fn allows(store: Part, plan: Part, data: Option<Part>, lba: u64, bytes: usize) -> bool {
    let Some(data) = data else {
        return true;
    };
    let sectors = (bytes as u64).div_ceil(SECTOR).max(1);
    let Some(end) = lba.checked_add(sectors) else {
        return false;
    };
    let holds = |p: Part| lba >= p.0 && p.0.checked_add(p.1).is_some_and(|e| end <= e);
    holds(store) || holds(plan) || holds(data)
}
