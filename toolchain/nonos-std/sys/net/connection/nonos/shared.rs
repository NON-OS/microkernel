// What every copy of one socket shares: its timeouts, its nonblocking mode,
// the number of its next read and the peer a datagram socket connected to.
// try_clone hands out a second std value over the same net.sockets handle
// (a dup of its descriptor), and the copies are one socket: as dup(2)
// descriptors share O_NONBLOCK and SO_RCVTIMEO on Linux, a setter on one is
// seen by the other. The read number above all must be one: net.sockets
// hands a read bytes again to a read carrying the same number, so two
// copies counting apart would each be handed the bytes of the other.
//
// A socket type holds an `Arc<Shared>` and derefs to it, so its methods read
// `self.nonblocking` whichever copy they run on.

use crate::net::SocketAddr;
use crate::sync::{Arc, Mutex};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};

pub struct Shared {
    // 0 ms is no deadline; a nonblocking call waits 1 ms and answers
    // WouldBlock when that lapses.
    pub read_timeout_ms: AtomicU64,
    pub write_timeout_ms: AtomicU64,
    pub nonblocking: AtomicBool,
    // The number of the next read (transport/socket.rs, tcp_stream/io.rs).
    pub recv_seq: AtomicU32,
    // The peer the connect of a datagram socket named.
    pub peer: Mutex<Option<SocketAddr>>,
    // Held by a stream read or peek from the number it takes to the one it
    // leaves: two readers taking one number would both be handed the same
    // bytes. The reads of a socket are one at a time on Linux too.
    pub reading: Mutex<()>,
}

impl Shared {
    pub(crate) fn new() -> Arc<Shared> {
        Arc::new(Shared {
            read_timeout_ms: AtomicU64::new(0),
            write_timeout_ms: AtomicU64::new(0),
            nonblocking: AtomicBool::new(false),
            recv_seq: AtomicU32::new(0),
            peer: Mutex::new(None),
            reading: Mutex::new(()),
        })
    }
}
