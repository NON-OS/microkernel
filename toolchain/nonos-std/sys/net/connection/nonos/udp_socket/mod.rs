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

// A UDP socket over net.sockets. Holds its handle through a `Socket`
// descriptor (so close is RAII in the fd table) and the bound local address.
// The operations are split by concern into the sibling bind, io, recv and
// options modules.

mod bind;
mod io;
mod options;
mod recv;

use super::shared::Shared;
use super::socket::Socket;
use super::transport::unspecified;
use crate::fmt;
use crate::net::SocketAddr;
use crate::sync::Arc;
use crate::sys::FromInner;
use core::ops::Deref;
use core::sync::atomic::Ordering::Relaxed;

pub struct UdpSocket {
    pub(super) socket: Socket,
    pub(super) local: SocketAddr,
    // As those of TcpStream, with the peer connect named, for peer_addr: one for
    // every copy of the socket (shared.rs).
    pub(super) shared: Arc<Shared>,
}

impl Deref for UdpSocket {
    type Target = Shared;
    fn deref(&self) -> &Shared {
        &self.shared
    }
}

impl UdpSocket {
    pub(super) fn new(socket: Socket, local: SocketAddr) -> UdpSocket {
        UdpSocket { socket, local, shared: Shared::new() }
    }

    // The wait for a receive, and for a send.
    pub(super) fn read_wait(&self) -> u64 {
        if self.nonblocking.load(Relaxed) {
            1
        } else {
            self.read_timeout_ms.load(Relaxed)
        }
    }

    pub(super) fn write_wait(&self) -> u64 {
        if self.nonblocking.load(Relaxed) {
            1
        } else {
            self.write_timeout_ms.load(Relaxed)
        }
    }

    // A lapse in nonblocking mode is WouldBlock, as on every other platform.
    pub(super) fn lapse<T>(&self, r: crate::io::Result<T>) -> crate::io::Result<T> {
        match r {
            Err(e)
                if self.nonblocking.load(Relaxed) && e.kind() == crate::io::ErrorKind::TimedOut =>
            {
                Err(super::transport::not_ready())
            }
            other => other,
        }
    }

    pub(crate) fn socket(&self) -> &Socket {
        &self.socket
    }

    pub(crate) fn into_socket(self) -> Socket {
        self.socket
    }
}

impl FromInner<Socket> for UdpSocket {
    // Reconstruction from a bare descriptor: the bound address is not
    // recoverable from the table, so socket_addr reads as unspecified.
    fn from_inner(socket: Socket) -> UdpSocket {
        UdpSocket::new(socket, unspecified())
    }
}

impl fmt::Debug for UdpSocket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UdpSocket").field("local", &self.local).finish()
    }
}
