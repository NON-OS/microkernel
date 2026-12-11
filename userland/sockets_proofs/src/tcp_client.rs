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


//! net.sockets' client for net.tcp, from the source of the capsule, so its
//! stream read runs here against a net.tcp played by the test.

#[path = "../../capsule_net_sockets/src/clients/envelope.rs"]
pub mod envelope;
#[allow(dead_code)]
#[path = "../../capsule_net_sockets/src/clients/tcp.rs"]
pub mod tcp;
#[allow(dead_code)]
#[path = "../../capsule_net_sockets/src/clients/tcp_send.rs"]
mod tcp_send;
#[allow(dead_code)]
#[path = "../../capsule_net_sockets/src/clients/tcp_status.rs"]
mod tcp_status;
