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

//! net.nym `server` module as far as a frame goes before dispatch: the
//! header decode, and the reply the loop answers a refused frame with, and
//! the two handlers that bind a session to a destination or to the inbox.
//! The other handlers and the receive loop stay out.

#[path = "../../capsule_net_nym/src/server/authz.rs"]
pub mod authz;
#[path = "../../capsule_net_nym/src/server/link_health/mod.rs"]
pub mod link_health;
#[cfg(test)]
#[path = "link_tests/mod.rs"]
mod link_tests;
#[path = "../../capsule_net_nym/src/server/parse_req.rs"]
pub mod parse_req;
#[path = "../../capsule_net_nym/src/server/respond.rs"]
pub mod respond;
#[path = "../../capsule_net_nym/src/server/handlers/said.rs"]
pub mod said;

/// The handlers that hold a session to a destination or to the inbox, as they
/// ship, answering into the frame a proof hands them.
#[path = "server_handlers.rs"]
pub mod handlers;
