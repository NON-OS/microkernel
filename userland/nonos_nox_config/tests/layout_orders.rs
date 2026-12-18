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

//! The order slots settle proves a purchase from are the ones the compiler
//! placed: the map against the compiler layout of NoxWorkSettlement, the
//! members against the Order struct and the states settle_orders declares.

use nonos_nox_config::SETTLE_ORDER_STATE_MAX;
use nonos_nox_config::{SETTLE_ORDERS_SLOT, SETTLE_ORDER_BUYER, SETTLE_ORDER_HELD_UNTIL};
use nonos_nox_config::{SETTLE_ORDER_LISTING, SETTLE_ORDER_PRICE, SETTLE_ORDER_STATE};

const LAYOUT: &str = include_str!("fixtures/layout/NoxWorkSettlement.json");
const ORDERS: &str = include_str!("../../../nox/vyper/src/settle_orders.vy");

/// The slot `layout` gives `name`.
fn slot(name: &str) -> u64 {
    let at = LAYOUT.find(&format!("\"{name}\": {{")).unwrap_or_else(|| panic!("no {name}"));
    let entry = &LAYOUT[at..];
    let from = entry.find("\"slot\": ").unwrap() + 8;
    entry[from..].lines().next().unwrap().trim_end_matches(',').parse().unwrap()
}

/// The value of `NAME: constant(uint8) = value` in settle_orders.
fn constant(name: &str) -> u8 {
    let line = ORDERS.lines().find(|l| l.starts_with(&format!("{name}: constant("))).unwrap();
    line.rsplit("= ").next().unwrap().trim().parse().unwrap()
}

/// The names of the `struct Order:` members, in order.
fn order_members() -> Vec<&'static str> {
    let body = ORDERS.split("\nstruct Order:\n").nth(1).expect("struct");
    let lines = body.lines().take_while(|l| l.starts_with("    "));
    lines.filter_map(|l| l.trim().split(':').next()).collect()
}

#[test]
fn the_orders_map_sits_where_the_compiler_placed_it() {
    assert_eq!(slot("orders"), SETTLE_ORDERS_SLOT);
}

#[test]
fn the_offsets_follow_the_order_struct() {
    let members = order_members();
    let at = |n: &str| members.iter().position(|m| *m == n).unwrap() as u8;
    assert_eq!(members.len(), 5, "one slot each, nothing packed past price");
    assert_eq!(at("listingId"), SETTLE_ORDER_LISTING);
    assert_eq!(at("buyer"), SETTLE_ORDER_BUYER);
    assert_eq!(at("heldUntil"), SETTLE_ORDER_HELD_UNTIL);
    assert_eq!(at("state"), SETTLE_ORDER_STATE);
    assert_eq!(at("price"), SETTLE_ORDER_PRICE);
}

#[test]
fn the_states_run_from_held_to_refunded() {
    assert_eq!(constant("HELD"), 1);
    assert_eq!(constant("CONTESTED"), 2);
    assert_eq!(constant("PAID"), 3);
    assert_eq!(constant("REFUNDED"), SETTLE_ORDER_STATE_MAX);
}
