// What a net.sockets status means to a socket2 caller.

use std::io;

// The error codes of the service (capsule_net_sockets/src/protocol/errno.rs),
// mapped as the NONOS transport of std and the C library map them
// (abi/services.toml).
pub(crate) fn error(code: u16) -> io::Error {
    let (kind, what) = match code {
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
        18 => (io::ErrorKind::ConnectionRefused, "the peer refused the connection"),
        19 => (io::ErrorKind::TimedOut, "the connection was not established in time"),
        _ => (io::ErrorKind::Other, "net.sockets refused the request"),
    };
    io::Error::new(kind, what)
}
