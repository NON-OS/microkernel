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

// What a refusal from net.sockets or net.dns means, as an ErrorKind and a
// word: one table, shared with the C library (abi/services.toml).

use super::consts::{
    OP_ACCEPT, OP_BIND, OP_CONNECT, OP_LISTEN, OP_POLL, OP_RECV, OP_SEND, OP_SHUTDOWN,
};
use crate::io::{self, ErrorKind::*};

/// A net.sockets status. NO_TRANSPORT (6) is folded together in the service
/// from several causes, so its meaning depends on the call that met it.
pub(crate) fn status_error(op: u16, status: u16) -> io::Error {
    let (kind, what) = match status {
        1..=3 => (Other, "net.sockets did not understand the request"),
        4 => (InvalidInput, "request of the wrong length"),
        5 => (InvalidInput, "no such socket"),
        6 => match op {
            OP_CONNECT => {
                (NotConnected, "the connection was not established (refused, reset or timed out)")
            }
            OP_BIND | OP_LISTEN => (AddrInUse, "the address is in use"),
            OP_ACCEPT => (ConnectionAborted, "the connection was lost before it was accepted"),
            OP_SEND => (BrokenPipe, "the connection is gone"),
            OP_RECV => (ConnectionReset, "the connection is gone"),
            OP_POLL | OP_SHUTDOWN => (NotConnected, "the connection is gone"),
            _ => (Other, "no transport for the socket"),
        },
        7 => (QuotaExceeded, "the socket table is full"),
        8 => (Unsupported, "address family not supported"),
        9 => (Unsupported, "socket type not supported"),
        10 => (InvalidInput, "the socket is not bound"),
        12 => (NotConnected, "the socket is not connected"),
        13 => (InvalidInput, "the socket is already bound"),
        14 => (AddrNotAvailable, "the address is not available"),
        // A bind refused by the chosen network, not Direct: a bound UDP
        // port would take datagrams in the clear (capsule_net_sockets bind.rs).
        15 if op == OP_BIND => {
            (PermissionDenied, "the chosen network takes no datagrams in the clear")
        }
        15 => (PermissionDenied, "the name is refused"),
        16 => (HostUnreachable, "no DNS service to resolve the name"),
        17 => (InvalidInput, "the waiter is not a thread of this process"),
        18 => (WouldBlock, "nothing has arrived yet"),
        19 => (ConnectionRefused, "no listener took the connection"),
        _ => (Other, "net.sockets refused the request"),
    };
    io::Error::new(kind, what)
}

/// Whether a bind refused with `e` may still take another port: only a port
/// in use. A refusal by the route, or anything else, meets every port alike.
pub(crate) fn another_port_may_bind(e: &io::Error) -> bool {
    e.kind() == AddrInUse
}

/// A net.dns status, from either service that answers to the name: 7 and 9
/// are no such host, 6, 8 and 11 a failure to try again, and the rest a
/// lookup that will not succeed as asked.
pub(crate) fn dns_error(status: u16) -> io::Error {
    match status {
        7 | 9 => io::Error::new(NotFound, "no such host"),
        6 | 8 | 11 => io::Error::new(TimedOut, "the name could not be resolved now; try again"),
        12 => io::Error::new(PermissionDenied, "the chosen network resolves no name in the clear"),
        _ => io::Error::new(Other, "net.dns could not resolve the name"),
    }
}
