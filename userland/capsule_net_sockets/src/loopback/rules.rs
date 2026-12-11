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
