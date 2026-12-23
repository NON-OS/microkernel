// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Whether every PCI function of the machine is in segment 0, the one the
//! configuration ports reach: the MCFG names each segment it has a window for.

use super::find::find_table;
use super::tables::AcpiSdtHeader;

const FIRST_ENTRY: usize = 44;
const ENTRY_LEN: usize = 16;

/// Whether the windows of this MCFG are all of segment 0. Pure.
pub fn names_segment_0_alone(mcfg: &[u8]) -> bool {
    mcfg.get(FIRST_ENTRY..)
        .is_some_and(|windows| windows.chunks_exact(ENTRY_LEN).all(|w| w[8..10] == [0, 0]))
}

/// A machine without the table has the ports alone, so one segment.
pub fn one_pci_segment(rsdp: u64) -> bool {
    let at = find_table(rsdp, b"MCFG");
    if at == 0 {
        return true;
    }
    // SAFETY: find_table checked the sum of this table over the length its
    // header gives, in memory of the firmware that is mapped while boot
    // services run; the header is packed.
    let mcfg = unsafe {
        let length = (*(at as *const AcpiSdtHeader)).length as usize;
        core::slice::from_raw_parts(at as *const u8, length)
    };
    names_segment_0_alone(mcfg)
}
