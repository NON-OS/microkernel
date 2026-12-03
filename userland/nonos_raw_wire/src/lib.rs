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

//! net.raw's wire, NRAW version 1: a 16-byte header (magic, version, op,
//! request id, body length), the body after it; a reply is the request's
//! header with its body length, then a status i32, then its body. One crate,
//! so net.raw and every client of it read and write the same bytes.

#![no_std]

mod read;
mod status;
mod write;

pub use read::{answer, parse, u32_at, Request};
pub use status::*;
pub use write::{reply, request};

pub const MAGIC: u32 = 0x4E52_4157; // "NRAW"
pub const VERSION: u16 = 1;
pub const HEADER: usize = 16;

/// Open a raw socket. Body: `want` u32, WANT_INJECT and/or WANT_CAPTURE.
/// Reply body: the handle, u32.
pub const OP_OPEN: u16 = 1;
/// Send one IPv4 packet. Body: handle u32, then the packet, whole.
pub const OP_SEND: u16 = 2;
/// Take the next frame the lab card heard. Body: handle u32. Reply body:
/// frames missed since the last take, u32, then the frame.
pub const OP_RECV: u16 = 3;
/// Close a socket. Body: handle u32.
pub const OP_CLOSE: u16 = 4;

pub const WANT_INJECT: u32 = 1;
pub const WANT_CAPTURE: u32 = 2;

/// The largest IPv4 packet a send carries: an Ethernet payload.
pub const MAX_PACKET: usize = 1500;
/// The largest request and reply.
pub const MAX_REQUEST: usize = HEADER + 4 + MAX_PACKET;
pub const MAX_REPLY: usize = HEADER + 4 + 4 + 1514;
