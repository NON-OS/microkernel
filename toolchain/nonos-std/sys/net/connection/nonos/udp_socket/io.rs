// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

// UDP datagram I/O: send/send_to over the socket handle, plus connect (set
// the default peer). The reads, and the peeks it cannot do, are in recv.rs.

use super::UdpSocket;
use crate::io;
use crate::net::{SocketAddr, ToSocketAddrs};
use crate::sys::net::connection::nonos::transport::{
    OP_CONNECT, endpoint, err, send_timed, sk, v4_parts,
};

impl UdpSocket {
    // The service sends only where the socket is connected, so it is pointed
    // at `addr` for this datagram and back at its peer after, under the
    // peer's lock: the peer stays, and no send on another thread goes between.
    pub fn send_to(&self, buf: &[u8], addr: &SocketAddr) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        let (ip, port) = v4_parts(addr)?;
        let peer = self.peer.lock().unwrap_or_else(|e| e.into_inner());
        sk(OP_CONNECT, &endpoint(handle, ip, port), 0)?;
        let sent = self.lapse(send_timed(handle, buf, self.write_wait()));
        if let Some(back) = *peer {
            let (ip, port) = v4_parts(&back)?;
            sk(OP_CONNECT, &endpoint(handle, ip, port), 0)?;
        }
        sent
    }
    // Only to the connected peer: unconnected, the service would send to
    // wherever a last send_to pointed the socket.
    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        let peer = self.peer.lock().unwrap_or_else(|e| e.into_inner());
        if peer.is_none() {
            return Err(io::const_error!(io::ErrorKind::NotConnected, "send on a UDP socket with no peer"));
        }
        self.lapse(send_timed(handle, buf, self.write_wait()))
    }
    pub fn connect<A: ToSocketAddrs>(&self, addr: A) -> io::Result<()> {
        let handle = self.socket.handle()?;
        // Held across the service's connect, so a send_to on another thread
        // cannot point the socket back at the old peer in between.
        let mut peer = self.peer.lock().unwrap_or_else(|e| e.into_inner());
        let mut last = err("no address");
        for a in addr.to_socket_addrs()? {
            let (ip, port) = match v4_parts(&a) {
                Ok(v) => v,
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            match sk(OP_CONNECT, &endpoint(handle, ip, port), 0) {
                Ok(_) => {
                    *peer = Some(a);
                    return Ok(());
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}
