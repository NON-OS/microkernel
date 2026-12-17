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

//! The slots settle proves are the ones the compiler placed: each constant
//! is held to the `vyper -f layout` output of NoxChunkEscrow (0.4.3, kept
//! in fixtures/layout), and the Order members to the struct the contract
//! source declares, in its order.

use nonos_nox_config::{OrderMember, ESCROW_CREDIT_SLOT, ESCROW_ORDERS_SLOT};

const LAYOUT: &str = include_str!("fixtures/layout/NoxChunkEscrow.json");
const SOURCE: &str = include_str!("../../../nox/vyper/src/NoxChunkEscrow.vy");

/// The slot and type the layout gives `name`.
fn placed(name: &str) -> (u64, &'static str) {
    let at = LAYOUT.find(&format!("\"{name}\": {{")).unwrap_or_else(|| panic!("no {name}"));
    let entry = &LAYOUT[at..];
    let entry = &entry[..entry.find('}').unwrap()];
    let field = |key: &str| {
        let from = entry.find(&format!("\"{key}\": ")).unwrap() + key.len() + 4;
        entry[from..].lines().next().unwrap().trim().trim_end_matches(',').trim_matches('"')
    };
    (field("slot").parse().unwrap(), field("type"))
}

#[test]
fn the_orders_map_sits_where_the_compiler_placed_it() {
    assert_eq!(placed("orders"), (ESCROW_ORDERS_SLOT, "HashMap[bytes32, Order]"));
}

#[test]
fn the_credit_map_sits_where_the_compiler_placed_it() {
    assert_eq!(placed("credit"), (ESCROW_CREDIT_SLOT, "HashMap[address, uint256]"));
}

#[test]
fn order_members_follow_the_struct_the_source_declares() {
    let body = SOURCE.split("\nstruct Order:\n").nth(1).expect("struct Order");
    let declared: Vec<&str> = body
        .lines()
        .take_while(|l| l.starts_with("    "))
        .map(|l| l.trim().split(':').next().unwrap())
        .collect();
    let ours: Vec<&str> = OrderMember::ALL.iter().map(|m| m.name()).collect();
    assert_eq!(declared, ours);
    for (i, m) in OrderMember::ALL.iter().enumerate() {
        assert_eq!(*m as usize, i, "{} is not member {i}", m.name());
    }
}
