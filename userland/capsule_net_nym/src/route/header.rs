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

//! `build`: the route header for a session, from a route seed, the topology route it
//! picks, and `sphinx::build`.

use super::{seed, sphinx};
use crate::crypto::Key;
use crate::packet::PacketError;
use crate::topology;

pub const ROUTE_HEADER_LEN: usize = sphinx::ROUTE_HEADER_LEN;

pub fn build(
    id: u32,
    flags: u8,
    key: &Key,
    cred: &[u8; 32],
) -> Result<[u8; ROUTE_HEADER_LEN], PacketError> {
    let seed = seed::route_seed(id, flags, key, cred)?;
    let hops = topology::route(&seed).map_err(|_| PacketError::NoRoute)?;
    sphinx::build(id, flags, &seed, cred, &hops)
}
