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

//! Host proofs for the request header decode of the net.anon. Any process holding the
//! endpoint can send it any bytes; the `#[path]` includes pull in the real
//! decode and the reply it answers a refused frame with, under the `crate::`
//! paths their files name each other by.

// The cell geometry and flow windows the limits of the wire are written in.
pub mod cell;
pub mod circuit;

// The wire errnos, magic, ops and limits, which the decode names.
#[path = "../../capsule_net_anon/src/protocol/mod.rs"]
pub mod protocol;

// How long the directory waits out a network that is not up yet.
#[path = "../../capsule_net_anon/src/manager/cold_wait_rule.rs"]
pub mod cold_wait_rule;
// When the directory waits for a route that carries it.
#[path = "../../capsule_net_anon/src/manager/route_wait_rule.rs"]
pub mod route_wait_rule;
// What a consensus refused for its time window is said as.
#[path = "../../capsule_net_anon/src/manager/clock_rule.rs"]
pub mod clock_rule;
// How long the idle loop sleeps while cold, waiting for that sweep.
#[path = "../../capsule_net_anon/src/server/cold_idle.rs"]
pub mod cold_idle;

// How long the idle loop sleeps once Tor is up with nothing to do.
#[path = "../../capsule_net_anon/src/server/settled_idle.rs"]
pub mod settled_idle;

// How long the directory waits after a whole consensus drew no path.
#[path = "../../capsule_net_anon/src/manager/fetch_rule.rs"]
pub mod fetch_rule;
#[path = "../../capsule_net_anon/src/manager/no_path_rule.rs"]
pub mod no_path_rule;

// The warm circuit kept for installs: when it is drawn, who takes it, and
// when it goes.
#[path = "../../capsule_net_anon/src/manager/warm_rule.rs"]
pub mod warm_rule;

// Whether a DATA cell is within the delivery windows (manager/inbound/data.rs).
#[path = "../../capsule_net_anon/src/manager/window_rule.rs"]
pub mod window_rule;
/* The order the several streams of an install take circuits in. */
#[path = "../../capsule_net_anon/src/manager/spread_rule.rs"]
pub mod spread_rule;

// The SOCKS greeting and the install mark it may carry, the username and
// password, and the CONNECT request and its reply codes.
#[path = "../../capsule_net_anon/src/server/socks/auth_wire.rs"]
pub mod auth_wire;
#[path = "../../capsule_net_anon/src/server/socks/rep.rs"]
pub mod rep;
#[path = "../../capsule_net_anon/src/server/socks/request.rs"]
pub mod request;
#[path = "../../capsule_net_anon/src/server/socks/wire.rs"]
pub mod wire;

// A name on its way to an exit: the CONNECT the route link asks with, and
// the BEGIN net.anon asks the exit with (name_route_tests).
#[cfg(test)]
extern crate alloc;
#[cfg(test)]
#[path = "../../capsule_net_anon/src/stream/begin.rs"]
pub mod begin;
#[cfg(test)]
#[path = "../../nonos_route_link/src/socks.rs"]
pub mod route_socks;

// The header decode and the reply; not the handlers, the SOCKS front or the
// receive loop.
pub mod server;

#[cfg(test)]
mod clock_tests;
#[cfg(test)]
mod cold_idle_tests;
#[cfg(test)]
mod cold_wait_tests;
#[cfg(test)]
mod fetch_tests;
#[cfg(test)]
mod name_route_tests;
#[cfg(test)]
mod no_path_source_tests;
#[cfg(test)]
mod no_path_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod relay_header_tests;
#[cfg(test)]
mod route_wait_tests;
#[cfg(test)]
mod settled_idle_tests;
#[cfg(test)]
mod spread_tests;
#[cfg(test)]
mod warm_tests;
#[cfg(test)]
mod window_hop_tests;
#[cfg(test)]
mod window_tests;
#[cfg(test)]
mod wire_auth_tests;
#[cfg(test)]
mod wire_tests;
