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

//! Letting go of what a socket holds below this service: its TCP stream,
//! its UDP port, or its mixnet connection and the bytes kept for it.

use crate::clients::{nym, tcp, udp};
use crate::protocol::E_NO_TRANSPORT;
use crate::server::handlers::mixnet_residual;
use crate::sockets::{Kind, Socket};
use crate::state;

use super::release_gone::{let_go, NYM_NO_SESSION, TCP_NO_SOCKET, UDP_NO_PORT};

/// Release `sock` transport. An error leaves the entry of the socket for the
/// caller to keep, as a close that could not reach its transport does; a
/// transport that answers it holds nothing by that name has let go of it.
pub fn release(sock: &Socket) -> Result<(), u16> {
    let key = sock.key;
    // Nothing more is told of it; the transport close below ends
    // the watch of the net.core on it.
    crate::watch::unwatch(sock, false);
    // A connect still waiting on it is answered now, not at its deadline.
    super::connect::cancel_pending(key);
    // A tunnel is dropped, which ends its stream at the proxy, and a
    // blocking connect still waiting on its opening is answered now.
    if sock.tunnel {
        crate::tunnel::close(key);
    }
    // A loopback listener closes what still waits on it; a loopback stream
    // is its peer end of stream.
    match (sock.looped, sock.listening) {
        (true, true) => crate::loopback::listen::close_listener(key),
        (true, false) => crate::loopback::stream::close(key),
        _ => {}
    }
    if sock.kind == Kind::Stream
        && sock.transport_handle != 0
        && let_go(tcp::close(state::tcp(), sock.transport_handle), TCP_NO_SOCKET).is_err()
    {
        return Err(E_NO_TRANSPORT);
    }
    if sock.kind == Kind::Datagram {
        crate::loopback::dgram::forget(key);
        // A socket bound here alone holds no port at net.udp to give back.
        if let Some(local) = sock.local.filter(|_| !sock.here_only) {
            if let_go(udp::unbind(state::udp(), local.port), UDP_NO_PORT).is_err() {
                return Err(E_NO_TRANSPORT);
            }
        }
    }
    if sock.kind == Kind::Mixnet && sock.transport_handle != 0 {
        // Drop anything still held for this socket first, so a later socket
        // handed the same handle does not read bytes meant for this one.
        mixnet_residual::release(key);
        if let_go(nym::close(state::nym(), sock.transport_handle), NYM_NO_SESSION).is_err() {
            return Err(E_NO_TRANSPORT);
        }
    }
    super::recv_replay::release(key);
    super::held::release(key);
    super::shut::release(key);
    Ok(())
}
