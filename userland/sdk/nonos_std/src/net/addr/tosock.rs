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

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::any::SocketAddr;
use super::v4::SocketAddrV4;
use crate::io::{Error, ErrorKind, Result};

/// Where a connection is to go: an address, or a name and a port not yet
/// looked up. A name is looked up on this machine only on the Direct
/// network; on Nym or Tor the exit resolves it.
#[doc(hidden)]
pub enum Target {
    Addr([u8; 4], u16),
    Name(String, u16),
}

pub trait ToSocketAddrs {
    fn to_socket_addrs(&self) -> Result<Vec<SocketAddr>>;

    /// The target without looking a name up. Every address type is one
    /// already; a name keeps its name.
    #[doc(hidden)]
    fn target(&self) -> Result<Target> {
        let (ip, port) = resolve_addrs(self.to_socket_addrs()?)?;
        Ok(Target::Addr(ip, port))
    }
}

impl ToSocketAddrs for SocketAddr {
    fn to_socket_addrs(&self) -> Result<Vec<SocketAddr>> {
        Ok(vec![*self])
    }
}

impl ToSocketAddrs for SocketAddrV4 {
    fn to_socket_addrs(&self) -> Result<Vec<SocketAddr>> {
        Ok(vec![SocketAddr::V4(*self)])
    }
}

pub(crate) fn resolve<A: ToSocketAddrs>(addr: A) -> Result<([u8; 4], u16)> {
    resolve_addrs(addr.to_socket_addrs()?)
}

fn resolve_addrs(addrs: Vec<SocketAddr>) -> Result<([u8; 4], u16)> {
    let first = addrs
        .into_iter()
        .next()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "no address"))?;
    Ok(first.v4_parts())
}
