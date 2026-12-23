// The peer an accept answer names after the new handle, as the server
// writes it (capsule_net_sockets protocol/accept_body.rs): its IPv4
// address, then its port, little endian.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

/// The peer in `reply`, whose body starts at `body`, or None when the
/// answer names the handle alone, as an older net.sockets gives it.
pub(crate) fn accepted_peer(reply: &[u8], body: usize) -> Option<SocketAddr> {
    let at = body.checked_add(4)?;
    let p: [u8; 6] = reply.get(at..at.checked_add(6)?)?.try_into().ok()?;
    let ip = Ipv4Addr::new(p[0], p[1], p[2], p[3]);
    Some(SocketAddr::V4(SocketAddrV4::new(ip, u16::from_le_bytes([p[4], p[5]]))))
}
