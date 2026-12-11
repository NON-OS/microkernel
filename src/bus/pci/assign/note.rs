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

//! `note_device`: the first pass over a function, which sizes each BAR
//! that already holds an address and records its range, before the second
//! pass assigns anything.

use super::access::{read16, read32, write16};
use super::command_rule::while_sizing;
use super::half_write::COMMAND;
use super::held::held_address;
use super::held_ranges::note;
use super::size::size_bar;

const FIRST_BAR: u8 = 0x10;
const BAR_COUNT: u8 = 6;

/// Record every held BAR of one function, with its decoders off while the
/// BARs are sized and its command register put back after. False when a
/// range could not be recorded.
pub(super) fn note_device(bus: u8, device: u8, function: u8) -> bool {
    let command = read16(bus, device, function, COMMAND);
    write16(bus, device, function, COMMAND, while_sizing(command));
    let mut kept = true;
    let mut index = 0;
    while index < BAR_COUNT {
        let offset = FIRST_BAR + index * 4;
        let Some(bar) = size_bar(bus, device, function, offset) else {
            index += 1;
            continue;
        };
        let low = read32(bus, device, function, offset);
        let high = bar.is_64bit.then(|| read32(bus, device, function, offset + 4));
        let base = held_address(low, high, bar.is_io);
        if base != 0 {
            kept &= note(bar.is_io, base, bar.size);
        }
        index += if bar.is_64bit { 2 } else { 1 };
    }
    write16(bus, device, function, COMMAND, command);
    kept
}
