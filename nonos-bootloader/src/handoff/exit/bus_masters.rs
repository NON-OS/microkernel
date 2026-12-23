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

//! Bus mastering off once the firmware has let go of its devices, so an engine
//! a driver of the firmware left armed writes no more memory. The rule is the
//! one the boot pass of the kernel uses (src/bus/pci/assign/boot_command.rs):
//! every endpoint, but a display, whose scanout may read through the bit, and
//! no bridge: a host or ISA bridge has the header of an endpoint, and its bit
//! is often fixed on. An Intel VMD keeps it too (vmd.rs). A driver turns the
//! bit on through its claim. Pure over the reads and writes of configuration
//! space.

use super::vmd::is_intel_vmd;

const ENABLE: u32 = 1 << 31;
const COMMAND: u32 = 0x04;
const CLASS: u32 = 0x08;
const HEADER: u32 = 0x0C;
const BUS_MASTER: u32 = 1 << 2;
const CLASS_DISPLAY: u32 = 0x03;
const CLASS_BRIDGE: u32 = 0x06;
const NOTHING: u32 = 0xFFFF;

/// Turn the bit off on each such function of segment 0; how many still have it
/// on when read back, which also lets what they posted land.
pub fn bus_masters_off(
    read: &mut impl FnMut(u32) -> u32,
    write: &mut impl FnMut(u32, u32),
) -> usize {
    let mut still_on = 0;
    for device in 0..256u32 * 32 {
        let first = ENABLE | device << 11;
        if read(first) & 0xFFFF == NOTHING {
            continue;
        }
        let functions = if read(first | HEADER) >> 16 & 0x80 != 0 { 8 } else { 1 };
        for function in 0..functions {
            let at = first | function << 8;
            let id = read(at);
            if id & 0xFFFF == NOTHING
                || is_intel_vmd(id)
                || read(at | HEADER) >> 16 & 0x7F != 0
                || matches!(read(at | CLASS) >> 24, CLASS_DISPLAY | CLASS_BRIDGE)
            {
                continue;
            }
            let command = read(at | COMMAND);
            if command & BUS_MASTER != 0 {
                /* The high half is the status, where a one written clears. */
                write(at | COMMAND, command & 0xFFFF & !BUS_MASTER);
                still_on += (read(at | COMMAND) & BUS_MASTER != 0) as usize;
            }
        }
    }
    still_on
}
