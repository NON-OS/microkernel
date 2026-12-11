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

// Establishing a TcpStream: walk the resolved addresses, open a socket and
// issue OP_CONNECT for each until one succeeds. net.sockets answers a connect
// when the handshake is up or has failed, giving up on a direct one after 8 s
// (capsule_net_sockets connect/pending/start.rs) and on one carried through
// Tor or Nym after 45 s, the bound on opening a tunnel (nonos_route_link
// OPEN_MS). A plain connect waits a little longer than the longer of the two,
// so the verdict of the service ends it. connect_timeout
// waits as long as it is told; a connect it abandons is closed by net.sockets
// when the handshake settles, since no caller heard it succeed.

use super::TcpStream;
use crate::io;
use crate::net::{SocketAddr, ToSocketAddrs};
use crate::sys::net::connection::nonos::names::name_of;
use crate::sys::net::connection::nonos::transport::{
    OP_CONNECT, OP_CONNECT_HOST, close, endpoint, err, open_socket, sk_timed, v4_parts,
};
use crate::time::Duration;
use crate::vec::Vec;

impl TcpStream {
    pub fn connect<A: ToSocketAddrs>(addr: A) -> io::Result<TcpStream> {
        let mut last = err("no address");
        for a in addr.to_socket_addrs()? {
            match Self::connect_addr(&a, CONNECT_WAIT_MS) {
                Ok(s) => return Ok(s),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn connect_addr(addr: &SocketAddr, wait_ms: u64) -> io::Result<TcpStream> {
        let (ip, port) = v4_parts(addr)?;
        let handle = open_socket(1)?;
        // An address this process gave a name off Direct goes by that name.
        let asked = match name_of(ip) {
            Some(name) => sk_timed(OP_CONNECT_HOST, &by_name(handle, port, &name), 0, wait_ms),
            None => sk_timed(OP_CONNECT, &endpoint(handle, ip, port), 0, wait_ms),
        };
        if let Err(e) = asked {
            close(handle);
            return Err(e);
        }
        Self::wrap(handle, *addr)
    }

    pub fn connect_timeout(addr: &SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
        if timeout.is_zero() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "zero timeout"));
        }
        // At least 1 ms: 0 would ask the kernel for its default wait instead.
        let ms = timeout.as_millis().clamp(1, u64::MAX as u128) as u64;
        Self::connect_addr(addr, ms)
    }
}

/// A connect by name: the handle, the port, the length of the name, the name
/// (capsule_net_sockets connect/parse_host.rs), little endian.
fn by_name(handle: u32, port: u16, name: &str) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + name.len());
    b.extend_from_slice(&handle.to_le_bytes());
    b.extend_from_slice(&port.to_le_bytes());
    b.extend_from_slice(&(name.len() as u16).to_le_bytes());
    b.extend_from_slice(name.as_bytes());
    b
}

/// How long a plain connect waits: past net.sockets' 45 s tunnel deadline.
const CONNECT_WAIT_MS: u64 = 46_000;
