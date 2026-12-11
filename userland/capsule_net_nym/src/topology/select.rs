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

//! `route`: one mix from each of layers 1 to 3 and an exit gateway, each drawn from the
//! installed directory by the seed with its own salt.

use alloc::vec::Vec;

use super::draw::draw;
use super::store;
use super::types::{Node, Role, RouteError};

/// One hop from each mix layer, then the gateway the packet leaves by.
///
/// Five nodes carry the packet, but only four of them are hops the header
/// holds a layer for. The entry gateway is the fifth: the client hands it the
/// packet over the websocket it already holds, and it forwards to the first
/// hop the mix packet names. Listing it as that first hop would ask it to
/// forward the packet to itself.
pub fn route(seed: &[u8; 32]) -> Result<[Node; 4], RouteError> {
    let nodes = store::snapshot()?;
    Ok([
        pick(&nodes, Role::Mix, 1, seed, 1)?,
        pick(&nodes, Role::Mix, 2, seed, 2)?,
        pick(&nodes, Role::Mix, 3, seed, 3)?,
        pick(&nodes, Role::ExitGateway, 0, seed, 4)?,
    ])
}

fn pick(
    nodes: &[Node],
    role: Role,
    layer: u8,
    seed: &[u8; 32],
    salt: u8,
) -> Result<Node, RouteError> {
    let matches = matching(nodes, role, layer);
    if matches.is_empty() {
        return Err(RouteError::MissingHop);
    }
    Ok(matches[draw(seed, salt, matches.len())])
}

fn matching(nodes: &[Node], role: Role, layer: u8) -> Vec<Node> {
    nodes
        .iter()
        .copied()
        .filter(|n| n.role == role && (role != Role::Mix || n.layer == layer))
        .collect()
}
