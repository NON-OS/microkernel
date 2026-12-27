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

//! net.sockets' `server` module as far as a frame goes before dispatch: the
//! header decode, and the reply the loop answers a refused frame with. The
//! handlers call the transports and stay out.

#[path = "../../capsule_net_sockets/src/server/parse_req.rs"]
pub mod parse_req;
#[path = "../../capsule_net_sockets/src/server/request.rs"]
pub mod request;
#[path = "../../capsule_net_sockets/src/server/respond.rs"]
pub mod respond;
// What a connect answered after its turn leaves on the caller's socket.
#[path = "../../capsule_net_sockets/src/server/handlers/connect/install_transport.rs"]
pub mod install_transport;
// The connects in flight: what one look decides, how each is answered,
// and a close's answer to one still waiting.
#[path = "pending/mod.rs"]
pub mod pending;
#[path = "../../capsule_net_sockets/src/server/handlers/connect/update_stream_nb.rs"]
pub mod update_stream_nb;
// The mixnet frame and the remainders a short read leaves.
#[path = "server_handlers.rs"]
pub mod handlers;
