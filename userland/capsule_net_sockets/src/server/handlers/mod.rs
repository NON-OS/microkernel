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

//! net.sockets request handlers and the rules they share.

mod accept;
mod addr_route;
mod app_route;
mod app_service;
mod bind;
mod close;
mod connect;
mod dispatch;
mod ephemeral;
mod getsockopt;
mod health;
pub(crate) mod held;
mod io;
#[cfg(feature = "recon-lab-route")]
mod lab_route;
mod listen;
mod listen_route;
mod listen_who;
mod local_dest;
mod mixnet_frame;
mod mixnet_recv;
mod mixnet_residual;
mod mixnet_send;
mod passive;
mod peek;
mod poll;
mod reap;
mod recv;
pub(crate) mod recv_cap;
mod recv_replay;
mod release;
mod release_gone;
mod route_chosen;
mod send;
mod send_held;
mod setsockopt;
pub(crate) mod shut;
mod shutdown;
mod socket;
mod watch;

pub use connect::{advance as advance_connects, waiting as connects_waiting};
pub use dispatch::dispatch;
pub use reap::reap_if_due;
pub use send_held::{pump as pump_sends, waiting as sends_waiting};
