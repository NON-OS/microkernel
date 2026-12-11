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

//! net.tcp served on smoltcp: connections, listeners, reads, writes and readiness.

pub mod accept;
pub mod close;
pub mod connect;
pub mod dispatch;
pub mod listen;
pub mod passive_body;
pub mod poll;
pub mod poll_bits;
pub mod recv;
pub mod recv_cap;
pub mod reset;
pub mod send;
pub mod smoltcp_state_to_code;
pub mod state;
pub mod watch;

pub use dispatch::dispatch;
