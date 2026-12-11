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

//! The bounds of what loopback holds for each socket and each process, kept
//! apart from the queues so the host proofs hold them. Each is far above
//! what a program talking to itself needs and far below what would let one
//! capsule fill this service.

/// Datagrams one socket holds unread; one past it is dropped, as UDP drops.
pub const DGRAM_QUEUE: usize = 64;
/// Bytes those datagrams may hold together.
pub const DGRAM_BYTES: usize = 128 * 1024;
/// The largest loopback datagram, as the library sends no larger.
pub const DGRAM_MAX: usize = 65_507;

/// Whether a socket holding `count` datagrams of `bytes` takes one of `len`.
pub fn dgram_fits(count: usize, bytes: usize, len: usize) -> bool {
    len <= DGRAM_MAX && count < DGRAM_QUEUE && bytes.saturating_add(len) <= DGRAM_BYTES
}

/// Bytes one loopback stream holds unread; a send past it waits for a read.
pub const STREAM_IN_MAX: usize = 64 * 1024;
/// Loopback listeners one process holds.
pub const LISTENERS_PER_PROCESS: usize = 8;
/// Loopback stream ends one process holds, its accepted ones among them.
pub const STREAMS_PER_PROCESS: usize = 64;
/// Connections one listener holds that are not yet accepted.
pub const BACKLOG_MAX: usize = 16;

/// Readable, writable and finished, as a tunnel (tunnel/rules.rs).
pub const READABLE: u8 = 0x01;
pub const WRITABLE: u8 = 0x02;
pub const FINISHED: u8 = 0x04;

/// Whether `len` more bytes fit behind `held` unread at the peer; an empty
/// queue takes any send, so none waits for room that cannot come.
pub fn stream_fits(held: usize, len: usize) -> bool {
    held == 0 || held.saturating_add(len) <= STREAM_IN_MAX
}

/// The readiness of an end: `inbound` bytes to read, `fin` once the peer sends
/// no more, and whether the peer is open with room for a send.
pub fn level(inbound: usize, fin: bool, peer_room: bool) -> u8 {
    let mut bits = 0;
    if inbound > 0 || fin {
        bits |= READABLE;
    }
    if peer_room {
        bits |= WRITABLE;
    }
    if inbound == 0 && fin {
        bits |= FINISHED;
    }
    bits
}
