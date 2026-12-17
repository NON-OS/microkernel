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
//! is held to the `vyper -f layout` output of NoxChunkEscrow and of
//! NoxListingRegistry (0.4.3, kept in fixtures/layout), and the Order and
//! Release members to the structs the contract sources declare, in order.

use nonos_nox_config::{
    OrderMember, ESCROW_CREDIT_SLOT, ESCROW_ORDERS_SLOT, REGISTRY_RELEASES_SLOT, RELEASE_MEMBERS,
};

const LAYOUT: &str = include_str!("fixtures/layout/NoxChunkEscrow.json");
const SOURCE: &str = include_str!("../../../nox/vyper/src/NoxChunkEscrow.vy");
const REGISTRY_LAYOUT: &str = include_str!("fixtures/layout/NoxListingRegistry.json");
const REGISTRY_SOURCE: &str = include_str!("../../../nox/vyper/src/NoxListingRegistry.vy");

/// The slot and type `layout` gives `name`.
fn placed(layout: &'static str, name: &str) -> (u64, &'static str) {
    let at = layout.find(&format!("\"{name}\": {{")).unwrap_or_else(|| panic!("no {name}"));
    let entry = &layout[at..];
    let entry = &entry[..entry.find('}').unwrap()];
    let field = |key: &str| {
        let from = entry.find(&format!("\"{key}\": ")).unwrap() + key.len() + 4;
        entry[from..].lines().next().unwrap().trim().trim_end_matches(',').trim_matches('"')
    };
    (field("slot").parse().unwrap(), field("type"))
}

#[test]
fn the_orders_map_sits_where_the_compiler_placed_it() {
    assert_eq!(placed(LAYOUT, "orders"), (ESCROW_ORDERS_SLOT, "HashMap[bytes32, Order]"));
}

#[test]
fn the_credit_map_sits_where_the_compiler_placed_it() {
    assert_eq!(placed(LAYOUT, "credit"), (ESCROW_CREDIT_SLOT, "HashMap[address, uint256]"));
}

#[test]
fn the_releases_map_sits_where_the_compiler_placed_it() {
    let want = (REGISTRY_RELEASES_SLOT, "HashMap[bytes32, HashMap[bytes32, Release]]");
    assert_eq!(placed(REGISTRY_LAYOUT, "releases"), want);
}

/// The member names of `struct name:` in `source`, in order.
fn members(source: &'static str, name: &str) -> Vec<&'static str> {
    let body = source.split(&format!("\nstruct {name}:\n")).nth(1).expect("struct");
    body.lines()
        .take_while(|l| l.starts_with("    "))
        .map(|l| l.trim().split(':').next().unwrap())
        .collect()
}

#[test]
fn release_members_follow_the_struct_the_source_declares() {
    assert_eq!(members(REGISTRY_SOURCE, "Release"), RELEASE_MEMBERS);
}

#[test]
fn order_members_follow_the_struct_the_source_declares() {
    let declared = members(SOURCE, "Order");
    let ours: Vec<&str> = OrderMember::ALL.iter().map(|m| m.name()).collect();
    assert_eq!(declared, ours);
    for (i, m) in OrderMember::ALL.iter().enumerate() {
        assert_eq!(*m as usize, i, "{} is not member {i}", m.name());
    }
}
