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

//! `Gateway` (IPv4, port, stream, transport, Ed25519 identity, TLS entry) and
//! `Transport` (raw TCP, or WebSocket over TLS); `link` names the connection
//! the shared key belongs to.

use crate::topology::TlsEntry;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    RawTcp,
    /// A WebSocket session carried inside TLS to the name of the gateway
    /// (gateway_client/wire.rs). There is no WebSocket in the clear: a
    /// gateway with no TLS entry is not dialled this way at all.
    WebSocket,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Gateway {
    pub ip: [u8; 4],
    pub port: u16,
    pub stream: u32,
    pub transport: Transport,
    /// The Ed25519 identity of the gateway from the directory. Zero means none was
    /// supplied and registration is skipped: there would be nothing to
    /// authenticate against.
    pub identity: [u8; 32],
    /// The name the certificate of the gateway carries, and the port it holds
    /// TLS sessions on. `port` above is that port when this is set.
    pub tls: Option<TlsEntry>,
}

impl Gateway {
    /// The connection this record names, which the shared key belongs to.
    pub fn link(&self) -> super::key_slot::Link {
        super::key_slot::Link { ip: self.ip, port: self.port, stream: self.stream }
    }
}
