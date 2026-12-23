// The bind of a net.sockets handle, which the TCP and UDP sockets share, so
// a refusal reads the same through either (refusal.rs).

use std::io;

use super::net::{endpoint, sk_code};
use super::refusal::bind_refusal;

const OP_BIND: u16 = 3;
// net.sockets answers a bind without waiting on the network.
const BIND_TIMEOUT_MS: u64 = 2000;

pub(super) fn bind_handle(handle: u32, ip: [u8; 4], port: u16) -> io::Result<()> {
    sk_code(OP_BIND, &endpoint(handle, ip, port), 0, BIND_TIMEOUT_MS)
        .map(drop)
        .map_err(bind_refusal)
}
