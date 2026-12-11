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

//! `TcpHeader` (ports, sequence, ACK, flags, window, MSS and window scale options),
//! the flag bits and the 20-byte minimum header.

pub const HDR_LEN_MIN: usize = 20;
pub const CHECKSUM_OFFSET: usize = 16;

pub const FLAG_FIN: u8 = 0x01;
pub const FLAG_SYN: u8 = 0x02;
pub const FLAG_RST: u8 = 0x04;
pub const FLAG_PSH: u8 = 0x08;
pub const FLAG_ACK: u8 = 0x10;

#[derive(Clone, Copy)]
pub struct TcpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub flags: u8,
    pub window: u16,
    /// The MSS option, when the segment carried a well formed one.
    pub mss: Option<u16>,
    /// The shift of the window scale option, when the segment carried one.
    pub wscale: Option<u8>,
}

impl TcpHeader {
    pub fn has_flag(&self, mask: u8) -> bool {
        self.flags & mask != 0
    }
}
