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

//! The open raw sockets: who holds each, what it was opened for, where its
//! capture reading stands and how fast it may send. A socket whose holder has
//! ended is closed, and one not used for LEASE_MS too, so a socket is never
//! kept for nobody, and the band's mark goes out with its last one. Pure: net_raw_proofs mounts
//! this file.

mod handles;
mod lease;

use nonos_raw_packet::rate::Bucket;

/// Sockets open at once.
pub const MAX: usize = 8;
/// A socket untouched this long is closed.
pub const LEASE_MS: u64 = 10_000;
/// Packets a socket may send in a burst, and per second after it.
pub const BURST: u32 = 256;
pub const PER_SEC: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Client {
    pub pid: u32,
    pub inject: bool,
    pub capture: bool,
    /// The next capture sequence number this socket reads.
    pub cursor: u64,
    pub last_ms: u64,
    pub bucket: Bucket,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Clients {
    slots: [Option<Client>; MAX],
    /// The generation each slot was opened under.
    opened: [u32; MAX],
    /// Bumped on every open, so a closed handle is not a later socket's.
    generation: u32,
}

/// A handle: the slot in the low byte, the open's generation above it.
fn handle(slot: usize, generation: u32) -> u32 {
    (generation << 8) | slot as u32
}
