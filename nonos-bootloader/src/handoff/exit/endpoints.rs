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

//! The PCI endpoints of segment 0, found through the reads of configuration
//! space: every function with the header of an endpoint, but the host and ISA
//! bridges on bus 0. Those belong to the chipset, often with the bit fixed on,
//! and are never listed either. Pure.

pub const COMMAND: u32 = 0x04;
pub const CLASS_DISPLAY: u32 = 0x03;

const ENABLE: u32 = 1 << 31;
const CLASS: u32 = 0x08;
const HEADER: u32 = 0x0C;
const HOST_BRIDGE: u32 = 0x0600;
const ISA_BRIDGE: u32 = 0x0601;
const BUS: u32 = 0xFF << 16;
const NOTHING: u32 = 0xFFFF;

/// Hand `each` the address the configuration ports take and the class of
/// every endpoint, with the reads.
pub fn endpoints<R: FnMut(u32) -> u32>(read: &mut R, mut each: impl FnMut(&mut R, u32, u32)) {
    for device in 0..256u32 * 32 {
        let first = ENABLE | device << 11;
        if read(first) & 0xFFFF == NOTHING {
            continue;
        }
        let functions = if read(first | HEADER) >> 16 & 0x80 != 0 { 8 } else { 1 };
        for function in 0..functions {
            let at = first | function << 8;
            if read(at) & 0xFFFF == NOTHING || read(at | HEADER) >> 16 & 0x7F != 0 {
                continue;
            }
            let class = read(at | CLASS) >> 16;
            if at & BUS != 0 || (class != HOST_BRIDGE && class != ISA_BRIDGE) {
                each(read, at, class >> 8);
            }
        }
    }
}
