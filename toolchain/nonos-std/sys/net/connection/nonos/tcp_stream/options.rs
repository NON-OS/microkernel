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

// The address queries and socket options std exposes on a TcpStream. The
// stack never delays a small segment, never lingers on close and sends with
// a time to live of 64, so a setter asking for that succeeds and anything
// else answers Unsupported, never a silent success. net.sockets reports
// neither a connection local address nor the peer of an accepted one, so those
// queries say so rather than invent 0.0.0.0:0. It has no half close either,
// so shutdown is Unsupported until the service gains one.

use super::TcpStream;
use crate::io;
use crate::net::{Shutdown, SocketAddr};
use crate::sys::net::connection::nonos::transport::{no, TTL};
use crate::sys::unsupported;
use crate::time::Duration;

impl TcpStream {
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        if self.peer.ip().is_unspecified() {
            return no("net.sockets does not report an accepted connection's peer address");
        }
        Ok(self.peer)
    }
    pub fn socket_addr(&self) -> io::Result<SocketAddr> {
        no("net.sockets does not report a connection's local address")
    }
    pub fn shutdown(&self, _: Shutdown) -> io::Result<()> {
        no("net.sockets has no half close; drop the stream to close it")
    }
    pub fn duplicate(&self) -> io::Result<TcpStream> {
        unsupported()
    }
    pub fn set_linger(&self, linger: Option<Duration>) -> io::Result<()> {
        if linger.is_none() { Ok(()) } else { no("the NONOS TCP stack does not linger on close") }
    }
    pub fn linger(&self) -> io::Result<Option<Duration>> {
        Ok(None)
    }
    pub fn set_nodelay(&self, nodelay: bool) -> io::Result<()> {
        if nodelay { Ok(()) } else { no("the NONOS TCP stack has no Nagle delay to turn on") }
    }
    pub fn nodelay(&self) -> io::Result<bool> {
        Ok(true)
    }
    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        if ttl == TTL { Ok(()) } else { no("the NONOS network stack sends with a fixed time to live of 64") }
    }
    pub fn ttl(&self) -> io::Result<u32> {
        Ok(TTL)
    }
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        Ok(None)
    }
}
