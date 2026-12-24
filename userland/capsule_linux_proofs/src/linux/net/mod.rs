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

//! The counts and sets poll and select take, the resolver, and the path a
//! stream outside the family takes: the route decision, what is said to
//! net.anon and read back, the SOCKS endpoint, the retry rule and the line
//! a person reads (routed/), and the bookkeeping of the socket table for it.

#[path = "../../../../capsule_linux/src/linux/net/bind_any.rs"]
pub mod bind_any;
#[path = "../../../../capsule_linux/src/linux/net/ready_sets.rs"]
pub mod ready_sets;

pub mod dns;

/* The route every capsule holding Network leaves by, and its bounds and
 * refusals: nonos_route_link. */
pub use crate::bounds::{NOT_YET_GAP_MS, OPEN_MS};
pub use crate::pick::{pick, Route, TOR_DOWN};
pub use crate::refusal::Proxy;
pub use crate::route_choice::{Chosen, How};

#[path = "../../../../capsule_linux/src/linux/net/guest_route.rs"]
pub mod guest_route;

#[path = "../../../../capsule_linux/src/linux/net/anon_answer/mod.rs"]
pub mod anon_answer;
#[path = "../../../../capsule_linux/src/linux/net/anon_ops.rs"]
pub mod anon_ops;
#[path = "../../../../capsule_linux/src/linux/net/anon_wire.rs"]
pub mod anon_wire;

pub mod sock;

/* The net.sockets opcodes a mirror fetch sends, and the wait of each. */
#[path = "../../../../capsule_linux/src/linux/net"]
pub mod sockets {
    pub mod ops;
}

/* The wire server of SERVE_ONE, answering from the door end of the table. */
pub mod serve_one;

/* The two calls the table makes to close a stream, recorded, not sent. */
pub mod anon_stream;
pub mod routed;
