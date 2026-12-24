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

//! The net.sockets opcodes a development build's local mirror (raw.rs) and
//! the install's fast route (install/image/fast.rs) use.

pub const OP_SOCKET: u16 = 2;
pub const OP_CONNECT_HOST: u16 = 12;
pub const OP_SEND: u16 = 7;
pub const OP_RECV: u16 = 8;
pub const OP_CLOSE: u16 = 9;

/// How long a connect may wait for its answer: net.sockets answers it after
/// the handshake or, for a mixnet socket, once the tunnel opens or fails
/// (OPEN_MS), and a call timeout of zero ends at five seconds.
pub const CONNECT_WAIT_MS: u64 = super::super::OPEN_MS as u64 + 5000;

/// The call timeout for `op`: a connect waits for its answer, any other
/// call keeps the kernel's default.
pub fn wait_ms(op: u16) -> u64 {
    match op {
        OP_CONNECT_HOST => CONNECT_WAIT_MS,
        _ => 0,
    }
}

/// The socket kinds the server offers: 1 stream, 2 datagram, 3 mixnet.
#[cfg(feature = "dev-mirror")]
pub const KIND_MIXNET: u16 = 3;
/* A plain stream, which only a development build's local mirror (raw.rs)
 * and the install's fast route (install/image/fast.rs) open. */
#[cfg(any(feature = "dev-mirror", feature = "install-fast-route"))]
pub const KIND_STREAM: u16 = 1;

/// The address family the server takes. It is not AF_INET: the number
/// is the server's own and the two only look alike.
pub const DOMAIN: u16 = 4;
