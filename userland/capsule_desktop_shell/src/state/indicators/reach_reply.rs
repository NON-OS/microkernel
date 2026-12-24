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

//! net_core's answer to OP_REACH read: one byte after the header, 2 when
//! nothing past the bound network answers. Free of IPC so the host proofs
//! include it unchanged.

pub const MAGIC: u32 = 0x4E44_4843;
pub const VERSION: u16 = 1;
pub const HDR_LEN: usize = 20;
pub const OP_REACH: u16 = 6;
/// net_core's byte for a network nothing past answers.
pub const NO_INTERNET: u8 = 2;

/// Whether the reach reply `rx` (header and one byte) says no internet. An
/// old net_core, an error or no answer says nothing.
pub fn says_no_internet(rx: &[u8]) -> bool {
    if rx.len() < HDR_LEN + 1 {
        return false;
    }
    let magic = u32::from_le_bytes([rx[0], rx[1], rx[2], rx[3]]);
    let op = u16::from_le_bytes([rx[6], rx[7]]);
    let errno = u16::from_le_bytes([rx[8], rx[9]]);
    magic == MAGIC && op == OP_REACH && errno == 0 && rx[HDR_LEN] == NO_INTERNET
}
