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

// UDP socket options and address queries. Timeouts and nonblocking are kept
// on the socket and applied to every send and receive. The stack sends with
// a time to live of 64 and has no broadcast or multicast, so a setter asking
// for what the stack does succeeds and anything else answers Unsupported,
// never a silent success. net.sockets reports the source of no datagram, so
// recv_from cannot name it.

use super::UdpSocket;
use crate::io;
use crate::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use crate::sys::net::connection::nonos::transport::{dur_to_ms, ms_to_dur, no, TTL};
use crate::time::Duration;
use core::sync::atomic::Ordering::Relaxed;

impl UdpSocket {
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        match *self.peer.lock().unwrap_or_else(|e| e.into_inner()) {
            Some(peer) => Ok(peer),
            None => Err(io::const_error!(io::ErrorKind::NotConnected, "the socket is not connected")),
        }
    }
    pub fn socket_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.local)
    }
    // The same socket, as a second value: its descriptor dup'd, and its
    // options and connected peer shared.
    pub fn duplicate(&self) -> io::Result<UdpSocket> {
        let socket = self.socket.duplicate()?;
        Ok(UdpSocket { socket, local: self.local, shared: crate::sync::Arc::clone(&self.shared) })
    }
    pub fn set_read_timeout(&self, t: Option<Duration>) -> io::Result<()> {
        if matches!(t, Some(d) if d.is_zero()) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "zero timeout"));
        }
        self.read_timeout_ms.store(dur_to_ms(t), Relaxed);
        Ok(())
    }
    pub fn set_write_timeout(&self, t: Option<Duration>) -> io::Result<()> {
        if matches!(t, Some(d) if d.is_zero()) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "zero timeout"));
        }
        self.write_timeout_ms.store(dur_to_ms(t), Relaxed);
        Ok(())
    }
    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(ms_to_dur(self.read_timeout_ms.load(Relaxed)))
    }
    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(ms_to_dur(self.write_timeout_ms.load(Relaxed)))
    }
    pub fn set_broadcast(&self, on: bool) -> io::Result<()> {
        if on { no("the NONOS network stack sends no broadcast") } else { Ok(()) }
    }
    pub fn broadcast(&self) -> io::Result<bool> {
        Ok(false)
    }
    pub fn set_multicast_loop_v4(&self, _: bool) -> io::Result<()> {
        no("the NONOS network stack has no multicast")
    }
    pub fn multicast_loop_v4(&self) -> io::Result<bool> {
        no("the NONOS network stack has no multicast")
    }
    pub fn set_multicast_ttl_v4(&self, _: u32) -> io::Result<()> {
        no("the NONOS network stack has no multicast")
    }
    pub fn multicast_ttl_v4(&self) -> io::Result<u32> {
        no("the NONOS network stack has no multicast")
    }
    pub fn set_multicast_loop_v6(&self, _: bool) -> io::Result<()> {
        no("the NONOS network stack is IPv4 only")
    }
    pub fn multicast_loop_v6(&self) -> io::Result<bool> {
        no("the NONOS network stack is IPv4 only")
    }
    pub fn join_multicast_v4(&self, _: &Ipv4Addr, _: &Ipv4Addr) -> io::Result<()> {
        no("the NONOS network stack has no multicast")
    }
    pub fn join_multicast_v6(&self, _: &Ipv6Addr, _: u32) -> io::Result<()> {
        no("the NONOS network stack is IPv4 only")
    }
    pub fn leave_multicast_v4(&self, _: &Ipv4Addr, _: &Ipv4Addr) -> io::Result<()> {
        no("the NONOS network stack has no multicast")
    }
    pub fn leave_multicast_v6(&self, _: &Ipv6Addr, _: u32) -> io::Result<()> {
        no("the NONOS network stack is IPv4 only")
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
    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        self.nonblocking.store(on, Relaxed);
        Ok(())
    }
}
