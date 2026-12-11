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

//! `config_address`: the value for port 0xCF8 (enable, bus, device,
//! function, dword register), or `None` for a device, function or offset
//! the word cannot carry.

/// The value port 0xCF8 takes: enable bit, then bus, device, function and the
/// dword-aligned register number. `None` for anything the word cannot carry:
/// an offset of 0x100 or more would otherwise alias onto the first 256 bytes,
/// and a device or function out of range onto a neighbour.
#[inline]
pub(in crate::drivers::pci::config) const fn config_address(
    bus: u8,
    device: u8,
    function: u8,
    offset: u16,
) -> Option<u32> {
    if device > 31 || function > 7 || offset >= super::super::route::LEGACY_LIMIT {
        return None;
    }
    Some(
        (1u32 << 31)
            | ((bus as u32) << 16)
            | ((device as u32) << 11)
            | ((function as u32) << 8)
            | ((offset as u32) & 0xFC),
    )
}
