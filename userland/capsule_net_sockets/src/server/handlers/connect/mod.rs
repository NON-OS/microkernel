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

//! The connect handlers: by address or name, blocking or not, and their steps.

mod connect_nym;
mod finish_host;
mod handle;
mod handle_host;
mod handle_nb;
mod host_target;
mod install_transport;
mod loop_connect;
mod parse_body;
mod parse_host;
mod parse_ipv4;
mod pending;
mod status;
mod status_host;
mod tunnel_connect;
mod update_datagram;
mod update_mixnet;
mod update_stream;
mod update_stream_nb;

pub use handle::handle;
pub use handle_host::{handle_host, handle_host_nb};
pub use handle_nb::handle as handle_nb;
pub use pending::{advance, cancel as cancel_pending, waiting};
