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

//! net.core `server` module as far as a frame goes before dispatch: the
//! header decode, the refusal the loop answers a frame it cannot decode
//! with, and the reply that carries it. The handlers and the receive loop
//! stay out.

#[path = "../../capsule_net_core/src/server/parse_req.rs"]
pub mod parse_req;
// The bodies of LISTEN and ACCEPT, as their handlers decode them.
#[path = "../../capsule_net_core/src/server/handlers/tcp/passive_body.rs"]
pub mod passive_body;
#[path = "../../capsule_net_core/src/server/runner/refuse.rs"]
pub mod refuse;
#[path = "../../capsule_net_core/src/server/respond.rs"]
pub mod respond;
// The turn of the serve loop: a poll or the once-a-second probes, never both.
#[cfg(test)]
mod accept_peer_tests;
#[cfg(test)]
mod passive_body_tests;
#[path = "../../capsule_net_core/src/server/runner/turn.rs"]
pub mod turn;
// The receive half of the loop, and the request id it keeps.
#[cfg(test)]
mod idle_tests;
#[cfg(test)]
mod reply_to_tests;
pub mod runner;
#[cfg(test)]
mod turn_glue_tests;
#[cfg(test)]
mod turn_tests;
