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

// UDP datagram reads: recv and recv_from, and peek and peek_from, which
// show the next datagram and leave it for the next read (transport/peek.rs).
//
// A datagram reaches net.sockets' reader as the UDP service hands it: four
// bytes of source IPv4 and two of source port (little endian) ahead of the
// payload (capsule_net_udp recv/deliver.rs, capsule_net_core udp/recv.rs).
// Those six bytes were returned as data, so every datagram read began with
// its sender address and recv_from named no sender. A read now asks for a
// whole datagram, takes the sender from those bytes and hands back the
// payload, cut to the buffer of the caller as UDP cuts it: the rest of that
// datagram is gone, not left for the next read.

use super::UdpSocket;
use crate::io;
use crate::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use crate::sys::net::connection::nonos::transport::{RECV_MAX, owed_read, peek, recv_numbered};
use crate::vec::Vec;

// Source IPv4 and port ahead of the payload of each datagram.
const SOURCE: usize = 6;

impl UdpSocket {
    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let handle = self.socket.handle()?;
        let mut whole: Vec<u8> = crate::vec![0u8; RECV_MAX];
        let n = self.lapse(recv_numbered(handle, &mut whole, self.read_wait(), false))?;
        Self::payload(&whole[..n], buf)
    }
    // A connected socket takes datagrams from its peer only, as connect(2)
    // makes a UDP socket do; one from anywhere else is dropped.
    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let (n, from) = self.recv_from(buf)?;
            match *self.peer.lock().unwrap_or_else(|e| e.into_inner()) {
                Some(peer) if peer != from => continue,
                _ => return Ok(n),
            }
        }
    }
    pub fn peek_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let handle = self.socket.handle()?;
        let mut whole: Vec<u8> = crate::vec![0u8; RECV_MAX];
        let n = self.lapse(peek(handle, &mut whole, owed_read(handle), self.read_wait(), false))?;
        Self::payload(&whole[..n], buf)
    }
    // A connected socket shows the next datagram of its peer: one from anywhere
    // else is dropped, as recv drops it.
    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let (n, from) = self.peek_from(buf)?;
            match *self.peer.lock().unwrap_or_else(|e| e.into_inner()) {
                Some(peer) if peer != from => {
                    let mut drop = [0u8; 1];
                    self.recv_from(&mut drop)?;
                }
                _ => return Ok(n),
            }
        }
    }

    // The sender ahead of the payload of a datagram, and the payload cut to `buf`.
    fn payload(whole: &[u8], buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        if whole.len() < SOURCE {
            return Err(io::const_error!(io::ErrorKind::InvalidData, "a datagram reply without its source"));
        }
        let ip = Ipv4Addr::new(whole[0], whole[1], whole[2], whole[3]);
        let port = u16::from_le_bytes([whole[4], whole[5]]);
        let payload = &whole[SOURCE..];
        let len = payload.len().min(buf.len());
        buf[..len].copy_from_slice(&payload[..len]);
        Ok((len, SocketAddr::V4(SocketAddrV4::new(ip, port))))
    }
}
