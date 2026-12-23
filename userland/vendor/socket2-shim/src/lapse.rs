// A call net.sockets did not answer in time, and a nonblocking socket with
// nothing ready, said as std says them (nonos-std transport/status.rs): the
// raw OS errors ETIMEDOUT and EAGAIN, so raw_os_error reads them and their
// kinds are TimedOut and WouldBlock.

use std::io;

const EAGAIN: i32 = 11;
const ETIMEDOUT: i32 = 110;

/// A deadline that lapsed: ETIMEDOUT.
pub(crate) fn lapsed() -> io::Error {
    io::Error::from_raw_os_error(ETIMEDOUT)
}

/// Nothing ready on a nonblocking socket: EAGAIN.
pub(crate) fn not_ready() -> io::Error {
    io::Error::from_raw_os_error(EAGAIN)
}
