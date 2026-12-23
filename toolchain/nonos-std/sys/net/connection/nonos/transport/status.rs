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

// What a refusal from net.sockets or net.dns means. A net.sockets status is
// the io::Error carrying, as its raw OS error, the Linux errno one table
// shared with the C library names for it (abi/services.toml
// [sockets.status]), so its kind and text are those of Linux.

use super::consts::{
    OP_ACCEPT, OP_BIND, OP_CONNECT, OP_LISTEN, OP_POLL, OP_RECV, OP_SEND, OP_SHUTDOWN,
};
use crate::io::{self, ErrorKind::*};
use crate::sys::pal::errno::{
    EACCES, EADDRINUSE, EADDRNOTAVAIL, EAFNOSUPPORT, EAGAIN, EBADF, ECONNABORTED, ECONNREFUSED,
    ECONNRESET, EHOSTUNREACH, EINVAL, EIO, ENFILE, ENOTCONN, EPIPE, EPROTO, EPROTONOSUPPORT,
};

/// A net.sockets status. `NO_TRANSPORT` (6) is folded together in the service
/// from several causes, so its errno depends on the call that met it. A
/// status the table does not name is no errno.
pub(crate) fn status_error(op: u16, status: u16) -> io::Error {
    let errno = match status {
        1..=3 => EPROTO,
        4 | 10 | 13 | 17 => EINVAL,
        5 => EBADF,
        6 => match op {
            OP_CONNECT | OP_POLL | OP_SHUTDOWN => ENOTCONN,
            OP_BIND | OP_LISTEN => EADDRINUSE,
            OP_ACCEPT => ECONNABORTED,
            OP_SEND => EPIPE,
            OP_RECV => ECONNRESET,
            _ => EIO,
        },
        7 => ENFILE,
        8 => EAFNOSUPPORT,
        9 => EPROTONOSUPPORT,
        12 => ENOTCONN,
        14 => EADDRNOTAVAIL,
        // A name refused, or a bind refused by the chosen network, not
        // Direct: a bound UDP port would take datagrams in the clear
        // (capsule_net_sockets bind.rs).
        15 => EACCES,
        16 => EHOSTUNREACH,
        18 => EAGAIN,
        19 => ECONNREFUSED,
        _ => return io::Error::new(Other, "net.sockets refused the request"),
    };
    io::Error::from_raw_os_error(errno)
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
