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

//! The readiness bits UDP POLL answers for one bound socket, from what the
//! socket reports without being read: a datagram waiting, and room to queue
//! one. Pure, so net_core_proofs holds it against real smoltcp sockets.

use smoltcp::socket::udp::Socket;

use crate::protocol::udp::{POLL_READABLE, POLL_WRITABLE};

/// Neither `can_recv` nor `can_send` takes anything from the socket, so the
/// poll leaves every datagram for the RECV that follows it.
pub fn udp_poll_bits(sock: &Socket<'_>) -> u8 {
    let mut b = 0u8;
    if sock.can_recv() {
        b |= POLL_READABLE;
    }
    if sock.can_send() {
        b |= POLL_WRITABLE;
    }
    b
}
