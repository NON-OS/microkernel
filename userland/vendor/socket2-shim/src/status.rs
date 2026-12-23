// What a net.sockets status means to a socket2 caller, and to a mio one at
// a bind (mio sys/nonos/refusal.rs).

use std::io;

// The error codes of the service (capsule_net_sockets/src/protocol/errno.rs),
// mapped as the NONOS transport of std and the C library map them
// (abi/services.toml).
pub(crate) fn error(code: u16) -> io::Error {
    let (kind, what) = match code {
        1..=3 => (io::ErrorKind::Other, "net.sockets did not understand the request"),
        4 => (io::ErrorKind::InvalidInput, "request of the wrong length"),
        5 => (io::ErrorKind::InvalidInput, "no such socket"),
        // One code for a reset, a dead link and the handshake deadline alike,
        // so neither ConnectionRefused nor TimedOut would be true of it.
        6 => (
            io::ErrorKind::NotConnected,
            "the connection was not established (refused, reset or timed out)",
        ),
        7 => (io::ErrorKind::QuotaExceeded, "the socket table is full"),
        8 => (io::ErrorKind::Unsupported, "address family not supported"),
        9 => (io::ErrorKind::Unsupported, "socket type not supported"),
        10 => (io::ErrorKind::InvalidInput, "socket not bound"),
        12 => (io::ErrorKind::NotConnected, "socket not connected"),
        13 => (io::ErrorKind::InvalidInput, "the socket is already bound"),
        14 => (io::ErrorKind::AddrNotAvailable, "bad address"),
        // The chosen network, not Direct, refuses a name to resolve in the
        // clear, or a UDP port that would take datagrams in the clear.
        15 => (io::ErrorKind::PermissionDenied, "the chosen network refuses it in the clear"),
        16 => (io::ErrorKind::HostUnreachable, "no DNS service to resolve the name"),
        17 => (io::ErrorKind::InvalidInput, "the waiter is not a thread of this process"),
        18 => (io::ErrorKind::WouldBlock, "nothing has arrived yet"),
        19 => (io::ErrorKind::ConnectionRefused, "no listener took the connection"),
        _ => (io::ErrorKind::Other, "net.sockets refused the request"),
    };
    io::Error::new(kind, what)
}

// A bind meets NO_TRANSPORT (6) only for a port in use, so it reads as std
// reads a 6 at a bind; every other code means what it means anywhere.
pub(crate) fn bind_error(code: u16) -> io::Error {
    match code {
        6 => io::Error::new(io::ErrorKind::AddrInUse, "the address is in use"),
        _ => error(code),
    }
}
