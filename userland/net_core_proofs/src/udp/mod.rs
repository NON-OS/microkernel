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

//! net.core's UDP POLL bits, the capsule's own source, held against real
//! smoltcp UDP sockets passing real datagrams over the proofs' loopback link;
//! and the route gate of its sends and binds.

#[path = "../../../capsule_net_core/src/server/handlers/udp/poll_bits.rs"]
pub mod poll_bits;
#[path = "../../../capsule_net_core/src/server/handlers/udp/poll_body.rs"]
pub mod poll_body;
#[path = "../../../capsule_net_core/src/server/handlers/udp/route_gate.rs"]
pub mod route_gate;

#[cfg(test)]
mod poll_bits_tests;
#[cfg(test)]
mod poll_body_tests;
#[cfg(test)]
mod route_gate_tests;
