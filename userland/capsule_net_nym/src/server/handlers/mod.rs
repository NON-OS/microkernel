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

//! The handlers for each net.nym IPC op and the gateway receive path.

mod address;
mod close;
mod control;
mod cover;
mod deliver;
mod dispatch;
mod find_exit;
mod gateway;
mod get_exit;
mod health;
mod io;
mod listen_inbox;
mod open;
mod recv;
mod recv_accept;
mod recv_batch;
mod recv_control;
mod recv_drain;
mod replay_gate;
mod route_forward;
mod route_reply;
mod said;
mod send;
mod send_ready;
mod send_reply;
mod send_sphinx;
mod set_authority;
mod set_cover;
mod set_credential;
mod set_destination;
mod set_identity;
mod set_timing;
mod set_topology;
mod surb;
mod sync_directory;
mod timing_status;
mod top_up;
mod top_up_send;
mod topology_errno;
mod topology_status;

pub use dispatch::dispatch;
pub use recv_drain::drain_stream;
pub use send_ready::ready;
