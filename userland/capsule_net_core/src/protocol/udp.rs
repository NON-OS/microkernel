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

//! net.udp wire constants: magic NUDP, ops BIND through ARM, the poll bits
//! and the error codes, with E_PORT_IN_USE equal to E_BIND_FAILED.

pub const MAGIC_NUDP: u32 = 0x4E55_4450;

pub const OP_BIND: u16 = 2;
pub const OP_UNBIND: u16 = 3;
pub const OP_SEND: u16 = 4;
pub const OP_RECV: u16 = 5;
// Non-consuming readiness for one bound port: bit0 a RECV would return a
// datagram, bit1 a SEND would be queued. A reactor waiting on many sockets
// asks this instead of draining them; UDP has no end of stream, so there is
// no FINISHED bit.
pub const OP_POLL: u16 = 6;
pub const POLL_READABLE: u8 = 0x01;
pub const POLL_WRITABLE: u8 = 0x02;
// WATCH, UNWATCH and ARM for a bound port, as on net.tcp (watch/).
pub const OP_WATCH: u16 = 7;
pub const OP_UNWATCH: u16 = 8;
pub const OP_ARM: u16 = 9;

pub const E_OK: u16 = 0;
pub const E_BAD_OP: u16 = 3;
pub const E_BAD_LEN: u16 = 4;
pub const E_NO_SOCKET: u16 = 5;
pub const E_BIND_FAILED: u16 = 6;
/// A port another client holds bound: the same code net.tcp answers a
/// LISTEN on a held port with (NKA-2026-127).
pub const E_PORT_IN_USE: u16 = E_BIND_FAILED;
pub const E_NOT_CONNECTED: u16 = 12;
pub const E_RX_EMPTY: u16 = 8;
pub const E_BAD_ADDR: u16 = 14;
/// A WATCH with every watch slot taken.
pub const E_NO_ROOM: u16 = 16;
/// SEND off the Direct route from anyone but an anonymity transport.
pub const E_REFUSED: u16 = 15;
