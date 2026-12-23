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

//! net.sockets' calls into net.core's TCP and UDP services, the capsule's
//! own source, over the shim's call: a proof plays net.core with
//! `set_responder` and sees exactly the frames the capsule sends.

#[path = "../../capsule_net_sockets/src/clients/envelope.rs"]
pub mod envelope;
#[path = "../../capsule_net_sockets/src/clients/tcp.rs"]
pub mod tcp;
#[path = "../../capsule_net_sockets/src/clients/tcp_send.rs"]
pub mod tcp_send;
#[path = "../../capsule_net_sockets/src/clients/tcp_status.rs"]
pub mod tcp_status;
#[path = "../../capsule_net_sockets/src/clients/udp.rs"]
pub mod udp;
#[path = "../../capsule_net_sockets/src/clients/watch.rs"]
pub mod watch;

pub use envelope::Failed;
