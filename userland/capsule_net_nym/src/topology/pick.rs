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

//! `pick`: one hop of a role and layer drawn from a node list by the route
//! seed. Pure, over the list it is given, so the proofs hold it.

extern crate alloc;

use alloc::vec::Vec;

use super::draw::draw;
use super::types::{Node, Role, RouteError};

/// The hop of `role` (and, for a mix, of `layer`) the seed draws with
/// `salt`, or `MissingHop` when the directory holds none.
pub fn pick(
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
