// What a net.sockets answer names: the handle of a SOCKET or an ACCEPT, and
// after it for an accept the peer, as the server writes them
// (capsule_net_sockets protocol/accept_body.rs): the handle, then the IPv4
// address and port of the peer, little endian.

use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

/// The handle in `reply`, whose body starts at `body`. A reply too short to
/// hold one, or one naming 0, which net.sockets never hands out, is refused
/// rather than registered as a socket.
pub(crate) fn handle(reply: &[u8], body: usize) -> io::Result<u32> {
    let named = body.checked_add(4).and_then(|end| reply.get(body..end));
    match named.and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_le_bytes) {
        Some(0) | None => {
            Err(io::Error::new(io::ErrorKind::InvalidData, "net.sockets named no handle"))
        }
        Some(h) => Ok(h),
    }
}

/// The peer in `reply`, or None when the answer names the handle alone, as
/// an older net.sockets gives it.
pub(crate) fn peer(reply: &[u8], body: usize) -> Option<SocketAddr> {
    let at = body.checked_add(4)?;
    let p: [u8; 6] = reply.get(at..at.checked_add(6)?)?.try_into().ok()?;
    let ip = Ipv4Addr::new(p[0], p[1], p[2], p[3]);
    Some(SocketAddr::V4(SocketAddrV4::new(ip, u16::from_le_bytes([p[4], p[5]]))))
}
