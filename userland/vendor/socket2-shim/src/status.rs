// What a net.sockets status means to a socket2 caller, and to a mio one at
// a bind (mio sys/nonos/refusal.rs).

use std::io;

// The error codes of the service (capsule_net_sockets/src/protocol/errno.rs),
// each the io::Error carrying, as its raw OS error, the Linux errno the
// NONOS transport of std and the C library name for it (abi/services.toml),
// as the socket2 of Linux reports a refusal; std decodes and words it.
const EBADF: i32 = 9;
const EAGAIN: i32 = 11;
const EACCES: i32 = 13;
const EINVAL: i32 = 22;
const ENFILE: i32 = 23;
const EPROTO: i32 = 71;
const EPROTONOSUPPORT: i32 = 93;
const EAFNOSUPPORT: i32 = 97;
const EADDRINUSE: i32 = 98;
const EADDRNOTAVAIL: i32 = 99;
const ENOTCONN: i32 = 107;
const ECONNREFUSED: i32 = 111;
const EHOSTUNREACH: i32 = 113;

pub(crate) fn error(code: u16) -> io::Error {
    let errno = match code {
        1..=3 => EPROTO,
        4 | 10 | 13 | 17 => EINVAL,
        5 => EBADF,
        // 6 is one code for a reset, a dead link and the handshake deadline
        // alike, which a connect reads as ENOTCONN, as std does.
        6 | 12 => ENOTCONN,
        7 => ENFILE,
        8 => EAFNOSUPPORT,
        9 => EPROTONOSUPPORT,
        14 => EADDRNOTAVAIL,
        // The chosen network, not Direct, refuses a name to resolve in the
        // clear, or a UDP port that would take datagrams in the clear.
        15 => EACCES,
        16 => EHOSTUNREACH,
        18 => EAGAIN,
        19 => ECONNREFUSED,
        _ => return io::Error::new(io::ErrorKind::Other, "net.sockets refused the request"),
    };
    io::Error::from_raw_os_error(errno)
}

// A bind meets NO_TRANSPORT (6) only for a port in use, so it reads as std
// reads a 6 at a bind; every other code means what it means anywhere.
pub(crate) fn bind_error(code: u16) -> io::Error {
    match code {
        6 => io::Error::from_raw_os_error(EADDRINUSE),
        _ => error(code),
    }
}
