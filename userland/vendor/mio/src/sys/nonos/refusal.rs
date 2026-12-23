// What a refused bind tells a mio caller: the net.sockets status read
// through the table of the socket2 of NONOS, which reads every code as std
// and abi/services.toml do, so a bind through tokio fails as one through
// std::net does.

use std::io;

#[path = "../../../../socket2-shim/src/status.rs"]
mod status;

/// The error of a bind net.sockets refused with `refused`, or of a call
/// that never had its answer (None).
pub(super) fn bind_refusal(refused: Option<u16>) -> io::Error {
    match refused {
        Some(code) => status::bind_error(code),
        None => io::Error::new(io::ErrorKind::Other, "net.sockets OP_BIND failed"),
    }
}
