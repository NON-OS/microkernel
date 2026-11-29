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

//! A pull's connection on the route it was given (via.rs): net.tcp on
//! Direct, net.anon otherwise. The tunnel closes when it is dropped, which
//! every caller does after `close`.

use alloc::vec::Vec;

use super::connect::{tcp, Rx, Tcp};
use super::routed::Routed;
use super::via::Via;

pub enum Conn {
    Tcp(Tcp),
    Routed(Routed),
}

/// A connection to `host` at `port` on `via`; None when it cannot be made.
pub fn connect(via: Via, host: &[u8], port: u16) -> Option<Conn> {
    match via {
        Via::Direct(ip) => tcp(ip, port).map(Conn::Tcp),
        Via::Anon(anon) => Routed::open(anon, host, port).map(Conn::Routed),
    }
}

impl Conn {
    pub fn send(&self, data: &[u8]) -> bool {
        match self {
            Conn::Tcp(c) => c.send(data),
            Conn::Routed(c) => c.send(data),
        }
    }

    pub fn recv(&self, out: &mut Vec<u8>) -> Rx {
        match self {
            Conn::Tcp(c) => c.recv(out),
            Conn::Routed(c) => c.recv(out),
        }
    }

    pub fn state(&self) -> u8 {
        match self {
            Conn::Tcp(c) => c.state(),
            Conn::Routed(c) => c.state(),
        }
    }

    pub fn close(&self) {
        if let Conn::Tcp(c) = self {
            c.close();
        }
    }
}
