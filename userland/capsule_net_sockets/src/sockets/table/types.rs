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

//! `Socket` and `SOCKETS`: 256 slots, at most 128 per process, each with kind,
//! addresses, transport handle and tunnel or loopback state.

use core::sync::atomic::AtomicU32;
use spin::Mutex;

use crate::sockets::{Kind, LocalAddr4, RemoteAddr4, SocketKey};

pub const TABLE_CAP: usize = 256;
/// The most sockets one client holds at once, so no one client can take
/// every slot from the rest.
pub const PER_PID_MAX: usize = TABLE_CAP / 2;

#[derive(Clone, Copy)]
pub struct Socket {
    pub key: SocketKey,
    pub kind: Kind,
    pub local: Option<LocalAddr4>,
    pub remote: Option<RemoteAddr4>,
    pub transport_handle: u32,
    /// Connected off Direct: its bytes go through a tunnel this service
    /// holds (tunnel/), not through net.tcp, and transport_handle is 0.
    pub tunnel: bool,
    /// The readiness bits of a tunnel, kept here by the tunnel each time they
    /// change (tunnel/io.rs), so a poll or a watch reads them off the record.
    pub tunnel_level: u8,
    pub bound: bool,
    pub listening: bool,
    /// Carried by this service to a socket on this machine (loopback/): a
    /// stream of a loopback pair, or a listener only loopback reaches. Its
    /// readiness is kept in tunnel_level, as a tunnel is.
    pub looped: bool,
    /// A datagram socket bound here alone (loopback/dgram_rule.rs): net.udp
    /// holds no port for it, and it sends only to loopback.
    pub here_only: bool,
}

pub struct Table {
    pub(super) inner: Mutex<[Option<Socket>; TABLE_CAP]>,
    pub(super) next_handle: AtomicU32,
}

impl Table {
    pub const fn new() -> Self {
        Self { inner: Mutex::new([None; TABLE_CAP]), next_handle: AtomicU32::new(1) }
    }
}

pub static SOCKETS: Table = Table::new();
