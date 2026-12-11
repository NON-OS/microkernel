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

//! Socket storage before and after the first network link comes up.

use smoltcp::iface::{Interface, SocketHandle, SocketSet};

use crate::device::NicDevice;

/// A network link with the DHCP and DNS sockets created for it.
pub struct Link {
    /// Interface that exchanges frames with the bound device.
    pub iface: Interface,
    /// Device that owns the active Ethernet link.
    pub device: NicDevice,
    /// DHCP socket in the current socket set.
    pub dhcp_handle: SocketHandle,
    /// DNS sockets in lease order.
    pub dns: DnsSockets,
}

/// Bound sockets can receive local traffic before a network link exists.
pub struct NetState {
    /// Socket storage shared by local traffic and the active interface.
    pub sockets: SocketSet<'static>,
    /// Attached interface, when a network device has a link.
    pub link: Option<Link>,
}

impl NetState {
    /// Start with an empty socket set and no network device.
    pub fn offline() -> Self {
        Self { sockets: SocketSet::new(alloc::vec![]), link: None }
    }
}

/// Maximum number of DNS servers accepted from a lease.
pub const DNS_SERVERS: usize = 3;

/// Socket handles in the order supplied by DHCP.
pub type DnsSockets = [Option<SocketHandle>; DNS_SERVERS];

// SAFETY: the single service thread owns the socket set and accesses it
// only through the global mutex. References never escape its guard.
unsafe impl Send for NetState {}

/// IPv4 configuration learned through DHCP.
pub struct Lease {
    /// Leased IPv4 address.
    pub ip: [u8; 4],
    /// Network prefix length.
    pub prefix: u8,
    /// Gateway address.
    pub gw: [u8; 4],
    /// Preferred DNS address.
    pub dns: [u8; 4],
    /// Lease duration in seconds.
    pub secs: u32,
    /// Whether the lease is active.
    pub bound: bool,
}
