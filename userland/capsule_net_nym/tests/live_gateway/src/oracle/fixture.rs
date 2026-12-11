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

//! Keys and routing addresses for the routes the checks build.

use rand::RngCore;
use sphinx_packet::crypto::PrivateKey as StaticSecret;

pub(super) fn random_secret() -> StaticSecret {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    StaticSecret::from(bytes)
}

// A routing address as the capsule writes one: kind, port, then the octets.
pub(super) fn address(seed: u8) -> [u8; 32] {
    let mut addr = [0u8; 32];
    addr[0] = 4;
    addr[1..3].copy_from_slice(&1789u16.to_be_bytes());
    addr[3..7].copy_from_slice(&[10, 0, 0, seed + 1]);
    addr
}
