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

// UDP datagram I/O: recv/recv_from and send/send_to over the socket handle,
// plus connect (set the default peer). send_to points the socket at the
// destination with OP_CONNECT first. peek and peek_from are unsupported (the
// net stack has no peek yet); the source address is not reported, so recv_from
// returns the unspecified address.

use super::UdpSocket;
use crate::io;
use crate::net::{SocketAddr, ToSocketAddrs};
use crate::sys::net::connection::nonos::transport::{
    OP_CONNECT, endpoint, err, recv_numbered, send_timed, sk, unspecified, v4_parts,
};
use crate::sys::unsupported;

impl UdpSocket {
    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let n = self.recv(buf)?;
        Ok((n, unspecified()))
    }
    pub fn peek_from(&self, _: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        unsupported()
    }
    pub fn send_to(&self, buf: &[u8], addr: &SocketAddr) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        let (ip, port) = v4_parts(addr)?;
        sk(OP_CONNECT, &endpoint(handle, ip, port), 0)?;
        self.lapse(send_timed(handle, buf, self.write_wait()))
    }
    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        self.lapse(recv_numbered(handle, buf, self.read_wait(), false))
    }
    pub fn peek(&self, _: &mut [u8]) -> io::Result<usize> {
        unsupported()
    }
    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        self.lapse(send_timed(handle, buf, self.write_wait()))
    }
    pub fn connect<A: ToSocketAddrs>(&self, addr: A) -> io::Result<()> {
        let handle = self.socket.handle()?;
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
                    *self.peer.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
                    return Ok(());
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}
