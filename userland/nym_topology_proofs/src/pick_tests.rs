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

//! One route hop: a mix of the layer asked for, a gateway of the role asked
//! for, never another, and none when the directory holds no such node.

use super::pick::pick;
use super::types::{Node, Role, RouteError};

fn node(role: Role, layer: u8, id: u8) -> Node {
    Node {
        role,
        layer,
        delay_ms: 0,
        ip: [10, 0, 0, id],
        port: 1789,
        identity: [id; 32],
        packet_key: [id; 32],
        tls: None,
    }
}

fn pool() -> Vec<Node> {
    let mut out = Vec::new();
    for id in 0..30u8 {
        let role = [Role::Mix, Role::EntryGateway, Role::ExitGateway][usize::from(id % 3)];
        out.push(node(role, id % 4, id));
    }
    out
}

#[test]
fn a_hop_is_always_of_the_role_and_layer_asked() {
    let nodes = pool();
    for b in 0..=255u8 {
        let seed = [b; 32];
        for layer in 1..=3u8 {
            let hop = pick(&nodes, Role::Mix, layer, &seed, layer).ok().expect("a mix");
            assert!(hop.role == Role::Mix && hop.layer == layer, "seed {b} layer {layer}");
        }
        let exit = pick(&nodes, Role::ExitGateway, 0, &seed, 4).ok().expect("an exit");
        assert!(exit.role == Role::ExitGateway, "seed {b}");
    }
}

#[test]
fn a_role_or_layer_the_directory_lacks_is_a_missing_hop() {
    let nodes = vec![node(Role::Mix, 1, 1), node(Role::EntryGateway, 0, 2)];
    assert!(matches!(pick(&nodes, Role::Mix, 2, &[0; 32], 2), Err(RouteError::MissingHop)));
    assert!(matches!(pick(&nodes, Role::ExitGateway, 0, &[0; 32], 4), Err(RouteError::MissingHop)));
}
