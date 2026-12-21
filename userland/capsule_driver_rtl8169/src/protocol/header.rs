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

//! The NIC protocol's request header: its magic, version and length, and
//! the fields a request carries.

/// "NNET", the NIC protocol net_core and net_l2 speak (virtio-net's too).
/// The per-driver tag this replaced made every request from the stack
/// undecodable, so the wired NICs never served it.
pub const MAGIC: u32 = 0x4E4E_4554;
pub const VERSION: u16 = 1;
pub const HDR_LEN: usize = 20;
pub const RESP_HDR_LEN: usize = HDR_LEN;

#[derive(Debug, Clone, Copy)]
pub struct Request {
    pub op: u16,
    pub flags: u16,
    pub request_id: u32,
    pub payload_len: u32,
}
