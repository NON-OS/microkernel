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

//! the server of net.tcp: request handling, segment input and output, timers and retransmit.

pub mod handlers;
mod orphans;
mod parse_req;
pub mod persist;
pub mod readdress;
mod respond;
pub mod retransmit;
pub mod room;
mod runner;
pub mod sender;
mod tcp_rx;
mod tcp_tx;
mod tick;

pub use runner::run;
