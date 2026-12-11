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

//! Socket kinds (stream, datagram, mixnet), `SocketKey` (owning process and
//! handle) and the local and remote IPv4 addresses.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Stream,
    Datagram,
    Mixnet,
}

/// The name of a socket: the process that owns it (owner.rs) and its handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketKey {
    pub pid: u32,
    pub handle: u32,
}

impl SocketKey {
    /// The socket `handle` of the process `sender` runs in.
    pub fn of(sender: u32, handle: u32) -> SocketKey {
        SocketKey { pid: super::owner::process_of(sender), handle }
    }
}

#[derive(Clone, Copy)]
pub struct LocalAddr4 {
    pub port: u16,
}

#[derive(Clone, Copy)]
pub struct RemoteAddr4 {
    pub ip: [u8; 4],
    pub port: u16,
}
