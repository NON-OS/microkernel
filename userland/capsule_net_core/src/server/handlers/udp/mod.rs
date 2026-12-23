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

//! net.udp served on smoltcp: bound ports, datagrams and readiness.

pub mod bind;
pub mod dispatch;
pub mod poll;
pub mod poll_bits;
pub mod poll_body;
pub mod recv;
pub mod route_gate;
pub mod send;
pub mod unbind;
pub mod watch;

pub use dispatch::dispatch;
