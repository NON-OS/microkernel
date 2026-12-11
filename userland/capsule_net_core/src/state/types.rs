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

//! `NetState` (interface, sockets, NIC, DHCP and up to 3 DNS sockets) and `Lease`.

use smoltcp::iface::{Interface, SocketHandle, SocketSet};

use crate::device::NicDevice;

pub struct NetState {
    pub iface: Interface,
    pub sockets: SocketSet<'static>,
    pub device: NicDevice,
    pub dhcp_handle: SocketHandle,
    pub dns: DnsSockets,
}

/// Every DNS server a DHCP lease can name (the DHCP client of smoltcp keeps three).
pub const DNS_SERVERS: usize = 3;

/// One DNS socket per server the lease named, in the order of the lease.
pub type DnsSockets = [Option<SocketHandle>; DNS_SERVERS];

// SAFETY: net_core is single threaded (device/budget.rs): the NET Mutex
// is only ever taken by its one thread, so the state never crosses.
unsafe impl Send for NetState {}

pub struct Lease {
    pub ip: [u8; 4],
    pub prefix: u8,
    pub gw: [u8; 4],
    pub dns: [u8; 4],
    pub secs: u32,
    pub bound: bool,
}
