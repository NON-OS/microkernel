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

//! One PRD entry written into a command table.

use super::prdt::PrdtEntry;

/// Write one PRD entry. `dbc` is the field as `prd_count::prd_dbc` gives it.
pub(super) fn prdt_write(addr: u64, data_phys: u64, dbc: u32) {
    let entry =
        PrdtEntry { dba_low: data_phys as u32, dba_high: (data_phys >> 32) as u32, rsv: 0, dbc };
    // SAFETY: `addr` is the PRDT of slot 0's command table, mapped for the
    // port's life with room for the one entry (`CmdTable`).
    unsafe {
        core::ptr::write_volatile(addr as *mut PrdtEntry, entry);
    }
}
