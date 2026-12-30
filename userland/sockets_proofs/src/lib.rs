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

//! Host proofs for net.sockets' socket table, run on the real source.

extern crate alloc;

#[allow(clippy::manual_flatten)]
#[path = "../../capsule_net_sockets/src/sockets/mod.rs"]
pub mod sockets;

/// The two bounds of the table, read from the same source the capsule builds.
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../../capsule_net_sockets/src/sockets/table/types.rs"]
mod bounds;

// The wire errnos, magic and ops, which the header decode names.
#[path = "../../capsule_net_sockets/src/protocol/mod.rs"]
pub mod protocol;

// The header decode and the refusal reply.
pub mod server;

// The answer to a caller that arrives before the transports are found.
#[path = "../../capsule_net_sockets/src/early.rs"]
pub mod early;

// Readiness pushed to waiters: the watch table and the doorbell format.
pub mod watch;

// The calls into net.core, as the capsule makes them, and the ports they
// go to.
pub mod clients;
#[path = "../../capsule_net_sockets/src/loopback/mod.rs"]
pub mod loopback;
#[path = "../../capsule_net_sockets/src/server/handlers/release_gone.rs"]
pub mod release_gone;
#[path = "../../capsule_net_sockets/src/state.rs"]
pub mod state;
#[path = "../../capsule_net_sockets/src/tunnel/rules.rs"]
pub mod tunnel_rules;

/// The client half, nonos_socket, as every capsule that dials through
/// net.sockets links it: its reading of a reply frame.
#[cfg(test)]
pub mod socket_client;

#[cfg(test)]
mod bind_route_tests;
#[cfg(test)]
mod bind_stream_tests;
#[cfg(test)]
mod bind_tests;
#[cfg(test)]
mod connect_ask_tests;
#[cfg(test)]
mod connect_route_tests;
#[cfg(test)]
mod core_follow_tests;
#[cfg(test)]
mod early_tests;
#[cfg(test)]
mod envelope_tests;
#[cfg(test)]
mod fresh_table;
#[cfg(test)]
mod go_listen_tests;
#[cfg(test)]
mod go_status_tests;
#[cfg(test)]
mod held_reply_tests;
#[cfg(test)]
mod lab_route_tests;
#[cfg(test)]
mod loopback_bounds_tests;
#[cfg(test)]
mod loopback_dgram_edge_tests;
#[cfg(test)]
mod loopback_dgram_tests;
#[cfg(test)]
mod loopback_held_tests;
#[cfg(test)]
mod loopback_listen_tests;
#[cfg(test)]
mod loopback_rate;
#[cfg(test)]
mod loopback_rules_tests;
#[cfg(test)]
mod loopback_run_tests;
#[cfg(test)]
mod loopback_stream_tests;
#[cfg(test)]
mod passive_tests;
#[cfg(test)]
mod peek_held_tests;
#[cfg(test)]
mod poll_local_tests;
#[cfg(test)]
mod poll_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod release_gone_tests;
#[cfg(test)]
mod residual_tests;
#[cfg(test)]
mod send_held_tests;
#[cfg(test)]
mod socket_reply_tests;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod table_walk_tests;
#[cfg(test)]
mod tcp_read_tests;
#[cfg(test)]
mod tunnel_rules_tests;
#[cfg(test)]
mod watch_level_tests;
#[cfg(test)]
mod watch_model_tests;
#[cfg(test)]
mod watch_serve_tests;
#[cfg(test)]
mod watch_tests;

#[cfg(test)]
mod accept_peer_tests;
#[cfg(test)]
mod app_service_tests;
