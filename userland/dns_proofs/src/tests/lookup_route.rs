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

//! A lookup is sent upstream only on Direct (server/lookup_route.rs), and the
//! runner asks before any handler, so neither the cache nor the network is
//! reached off Direct.

use crate::protocol::{
    E_NOT_DIRECT, OP_FLUSH_CACHE, OP_HEALTHCHECK, OP_RESOLVE_A, OP_RESOLVE_AAAA, OP_SET_UPSTREAM,
};
use crate::server::lookup_route::lookup_route;

const RUNNER: &str = include_str!("../../../capsule_net_dns/src/server/runner.rs");
const CHOSEN: &str = include_str!("../../../capsule_net_dns/src/server/route_chosen.rs");

#[test]
fn a_lookup_off_the_direct_route_is_refused() {
    for op in [OP_RESOLVE_A, OP_RESOLVE_AAAA] {
        assert_eq!(lookup_route(op, || true), Ok(()), "op {op}");
        assert_eq!(lookup_route(op, || false), Err(E_NOT_DIRECT), "op {op}");
    }
}

#[test]
fn other_ops_never_ask_the_route() {
    for op in [OP_HEALTHCHECK, OP_FLUSH_CACHE, OP_SET_UPSTREAM, 0, u16::MAX] {
        assert_eq!(lookup_route(op, || panic!("asked")), Ok(()), "op {op}");
    }
}

#[test]
fn the_runner_asks_before_any_handler() {
    let at = |s: &str| RUNNER.find(s).unwrap_or_else(|| panic!("{s} is gone"));
    assert!(at("lookup_allowed(req.op)") < at("handlers::resolve_a::handle("));
    assert!(at("lookup_allowed(req.op)") < at("handlers::resolve_aaaa::handle("));
}

#[test]
fn only_the_direct_route_is_direct_and_a_refusal_is_said() {
    assert!(CHOSEN.contains("nonos_route_choice::read().choice == Choice::Direct"));
    assert!(!CHOSEN.contains("NetworkRoute"), "the choice is read only by nonos_route_choice");
    assert!(CHOSEN.contains("[DNS] lookup refused"));
}
