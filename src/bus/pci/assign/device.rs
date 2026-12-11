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

//! `assign_device`: with decoding turned off, sizes each of a function
//! six BARs and gives an address to those that hold none, leaving
//! firmware-assigned BARs untouched.

use super::access::{read16, read32, write16, write32};
use super::boot_command::boot_command;
use super::command_rule::{after_assign, while_sizing};
use super::half_write::COMMAND;
use super::held::held_address;
use super::size::size_bar;
use super::window::{alloc_io, alloc_mmio};

const FIRST_BAR: u8 = 0x10;
const BAR_COUNT: u8 = 6;

/// Give every unassigned BAR on one function an address.
///
/// A BAR that already holds one is left alone: firmware that assigned it may
/// have described the result to the OS by other means, and moving the window
/// afterwards would leave that description pointing at nothing.
pub(super) fn assign_device(bus: u8, device: u8, function: u8) -> bool {
    let command = read16(bus, device, function, COMMAND);
    write16(bus, device, function, COMMAND, while_sizing(command));

    let mut assigned = false;
    let (mut io_placed, mut mem_placed) = (false, false);
    let mut index = 0;
    while index < BAR_COUNT {
        let offset = FIRST_BAR + index * 4;
        let Some(bar) = size_bar(bus, device, function, offset) else {
            index += 1;
            continue;
        };

        let current = read32(bus, device, function, offset);
        let high = bar.is_64bit.then(|| read32(bus, device, function, offset + 4));
        if held_address(current, high, bar.is_io) != 0 {
            io_placed |= bar.is_io;
            mem_placed |= !bar.is_io;
            index += if bar.is_64bit { 2 } else { 1 };
            continue;
        }

        let base = if bar.is_io { alloc_io(bar.size) } else { alloc_mmio(bar.size) };
        if let Some(base) = base {
            let low = (base as u32) | (current & if bar.is_io { 0x3 } else { 0xF });
            write32(bus, device, function, offset, low);
            if bar.is_64bit {
                write32(bus, device, function, offset + 4, (base >> 32) as u32);
            }
            assigned = true;
            io_placed |= bar.is_io;
            mem_placed |= !bar.is_io;
        }

        index += if bar.is_64bit { 2 } else { 1 };
    }

    // A decoder on where a BAR of its kind holds an address; Bus Master never
    // set, and off but on a display (K10a).
    let class = (read32(bus, device, function, 0x08) >> 24) as u8;
    let decoding = after_assign(command, io_placed, mem_placed);
    write16(bus, device, function, COMMAND, boot_command(decoding, class));
    assigned
}
