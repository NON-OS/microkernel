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

//! The handlers of net.nym that bind a session: to a destination, or to the
//! inbox, with the readers of a request body they share.

#[path = "../../capsule_net_nym/src/server/handlers/io.rs"]
pub mod io;
#[path = "../../capsule_net_nym/src/server/handlers/listen_inbox.rs"]
pub mod listen_inbox;
#[path = "../../capsule_net_nym/src/server/handlers/set_destination.rs"]
pub mod set_destination;
