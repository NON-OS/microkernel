// NONOS Operating System (AGPL-3.0-or-later)
//! The UDP socket of a client on the stack of net.core.

use smoltcp::iface::SocketHandle;
use smoltcp::socket::udp::{PacketBuffer, PacketMetadata, Socket};

use crate::router::{ADDRESS, ECHO};
use crate::state;
use crate::world::{World, FULL};

impl World {
    pub fn socket(&self, from: u16) -> SocketHandle {
        socket(from)
    }

    pub fn send(&self, s: SocketHandle, fill: u8) -> bool {
        send(s, fill)
    }

    pub fn came(&self, s: SocketHandle) -> Option<Vec<u8>> {
        came(s)
    }
}

pub fn socket(from: u16) -> SocketHandle {
    let room = || PacketBuffer::new(vec![PacketMetadata::EMPTY; 8], vec![0; 8 * FULL]);
    let mut s = Socket::new(room(), room());
    s.bind(from).expect("a free port");
    state::with_sockets(|set| set.add(s))
}

/// Hand the stack a full datagram of `fill` for the echo port of the router.
pub fn send(s: SocketHandle, fill: u8) -> bool {
    let to = (ADDRESS, ECHO);
    state::with_sockets(|set| set.get_mut::<Socket>(s).send_slice(&[fill; FULL], to).is_ok())
}

pub fn came(s: SocketHandle) -> Option<Vec<u8>> {
    state::with_sockets(|set| set.get_mut::<Socket>(s).recv().ok().map(|(data, _)| data.to_vec()))
}
