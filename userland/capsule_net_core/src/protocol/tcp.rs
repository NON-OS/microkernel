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

//! net.tcp wire constants: magic NTCP, ops LISTEN through ARM, the poll bits
//! and the error codes, including E_REFUSED and E_NO_ROOM.

pub const MAGIC_NTCP: u32 = 0x4E54_4350;

pub const OP_LISTEN: u16 = 2;
pub const OP_CONNECT: u16 = 3;
pub const OP_ACCEPT: u16 = 4;
pub const OP_SEND: u16 = 5;
pub const OP_RECV: u16 = 6;
pub const OP_CLOSE: u16 = 7;
/// Finish sending: the peer is sent FIN once what was written has gone, and
/// the connection stays the caller to read until the peer finishes too.
/// The split stack (capsule_net_tcp) numbers its own the same.
pub const OP_SHUTDOWN: u16 = 8;
pub const OP_STATE: u16 = 9;
// Non-consuming readiness poll: returns a bitmask (bit0 readable, bit1
// writable) for one connection, so an async reactor can wait on many sockets
// without draining any of them. This is the first primitive the PAL async
// runtime is built on.
pub const OP_POLL: u16 = 10;
pub const POLL_READABLE: u8 = 0x01;
pub const POLL_WRITABLE: u8 = 0x02;
/// The peer has finished sending, or the connection is closed, and nothing
/// is left to read: an empty read now means the end, not a wait.
pub const POLL_FINISHED: u8 = 0x04;
// Readiness pushed rather than polled (watch/): WATCH a connection or a
// listener for readable or writable, UNWATCH it, and ARM, which says the
// last doorbell arrived and answers what is yet to be told. ARM is one
// table across both protocols, so either service answers it.
pub const OP_WATCH: u16 = 11;
pub const OP_UNWATCH: u16 = 12;
pub const OP_ARM: u16 = 13;

pub const E_OK: u16 = 0;
pub const E_BAD_OP: u16 = 3;
pub const E_BAD_LEN: u16 = 4;
pub const E_NO_SOCKET: u16 = 5;
pub const E_PORT_IN_USE: u16 = 6;
pub const E_RX_EMPTY: u16 = 11;
pub const E_NOT_CONNECTED: u16 = 12;
pub const E_BAD_ADDR: u16 = 13;
/// LISTEN from anyone but net.sockets, or off the Direct route; CONNECT off
/// the Direct route from anyone but an anonymity transport.
pub const E_REFUSED: u16 = 14;
/// ACCEPT with a connection ready and no connection handle left for the
/// caller: the connection stays queued for an accept after a close.
pub const E_NO_ROOM: u16 = 16;
