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

// A listening TCP socket over net.sockets: bind then listen on a resolved
// address, and accept a connection into a fresh TcpStream. The handle is
// owned through a `Socket` descriptor so close is RAII in the fd table. The
// local address is remembered for socket_addr. Nonblocking is kept on the
// listener; ttl takes the stack 64 and only_v6 answers Unsupported, the
// stack being IPv4 only.

use crate::fmt;
use crate::io;
use crate::net::{SocketAddr, ToSocketAddrs};
use crate::sys::FromInner;
use crate::sys::net::connection::nonos::socket::Socket;
use crate::sys::net::connection::nonos::tcp_stream::TcpStream;
use crate::sys::net::connection::nonos::transport::{
    BODY, OP_ACCEPT, OP_LISTEN, TTL, bind_port, close, err, no, open_socket, read_u32, sk,
    sk_status, status_error, unspecified, v4_parts,
};
use super::shared::Shared;
use crate::sync::Arc;
use core::ops::Deref;
use core::sync::atomic::Ordering::Relaxed;

pub struct TcpListener {
    socket: Socket,
    local: SocketAddr,
    // Nonblocking, accept waits 1 ms and answers WouldBlock when none came;
    // one for every copy of the listener (shared.rs).
    shared: Arc<Shared>,
}

impl Deref for TcpListener {
    type Target = Shared;
    fn deref(&self) -> &Shared {
        &self.shared
    }
}

impl TcpListener {
    pub fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<TcpListener> {
        let mut last = err("no address");
        for a in addr.to_socket_addrs()? {
            match Self::bind_addr(&a) {
                Ok(l) => return Ok(l),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn bind_addr(addr: &SocketAddr) -> io::Result<TcpListener> {
        let (ip, port) = v4_parts(addr)?;
        let handle = open_socket(1)?;
        // Port 0 is a free port of the dynamic range (transport/ephemeral.rs).
        let mut local = *addr;
        local.set_port(bind_port(handle, ip, port).inspect_err(|_| close(handle))?);
        if let Err(e) = sk(OP_LISTEN, &handle.to_le_bytes(), 0) {
            close(handle);
            return Err(e);
        }
        Ok(TcpListener { socket: Socket::register(handle)?, local, shared: Shared::new() })
    }

    pub(crate) fn socket(&self) -> &Socket {
        &self.socket
    }

    pub(crate) fn into_socket(self) -> Socket {
        self.socket
    }

    pub fn socket_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.local)
    }
    /// net.sockets does not report the peer of an accepted connection, so
    /// the address returned is 0.0.0.0:0, and the peer_addr of the stream says
    /// Unsupported rather than repeat it.
    ///
    /// net.sockets answers an accept with no connection waiting at once,
    /// with E_NO_TRANSPORT or E_RX_EMPTY, so a blocking accept waits here and
    /// asks again; a nonblocking one answers WouldBlock.
    pub fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        let handle = self.socket.handle()?;
        let mut nap = 1u64;
        let rx = loop {
            match sk_status(OP_ACCEPT, &handle.to_le_bytes(), 8, 0)? {
                Ok(rx) => break rx,
                Err(6 | 18) if self.nonblocking.load(Relaxed) => {
                    return Err(io::Error::from(io::ErrorKind::WouldBlock));
                }
                Err(6 | 18) => {
                    crate::thread::sleep(crate::time::Duration::from_millis(nap));
                    nap = (nap * 2).min(10);
                }
                Err(status) => return Err(status_error(OP_ACCEPT, status)),
            }
        };
        let child = read_u32(&rx, BODY);
        Ok((TcpStream::wrap(child, unspecified())?, unspecified()))
    }
    // The same listener, as a second value: its descriptor dup'd and its
    // nonblocking mode shared. A connection is accepted by one of them.
    pub fn duplicate(&self) -> io::Result<TcpListener> {
        let socket = self.socket.duplicate()?;
        Ok(TcpListener { socket, local: self.local, shared: Arc::clone(&self.shared) })
    }
    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        if ttl == TTL { Ok(()) } else { no("the NONOS network stack sends with a fixed time to live of 64") }
    }
    pub fn ttl(&self) -> io::Result<u32> {
        Ok(TTL)
    }
    pub fn set_only_v6(&self, _: bool) -> io::Result<()> {
        no("the NONOS network stack is IPv4 only")
    }
    pub fn only_v6(&self) -> io::Result<bool> {
        no("the NONOS network stack is IPv4 only")
    }
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        Ok(None)
    }
    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        self.nonblocking.store(on, Relaxed);
        Ok(())
    }
}

impl FromInner<Socket> for TcpListener {
    // Reconstruction from a bare descriptor: the bound address is not
    // recoverable from the table, so socket_addr reads as unspecified.
    fn from_inner(socket: Socket) -> TcpListener {
        TcpListener { socket, local: unspecified(), shared: Shared::new() }
    }
}

impl fmt::Debug for TcpListener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TcpListener").field("local", &self.local).finish()
    }
}
