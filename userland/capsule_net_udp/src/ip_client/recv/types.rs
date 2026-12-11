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

//! `UdpInbound` (source, destination, segment), `RecvError`, and a 1500-byte
//! packet limit.

use alloc::vec::Vec;

pub const MAX_PACKET: usize = 1500;

#[derive(Clone, PartialEq, Eq)]
pub struct UdpInbound {
    pub src: [u8; 4],
    pub dst: [u8; 4],
    pub segment: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecvError {
    SendFailed,
    BadResponse,
    Empty,
    NoConfig,
    NotUdp,
    Other(u16),
}
