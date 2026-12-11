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

//! `handle_configured`: installs a new lease address and default route, replaces
//! the DNS sockets with one per named server, records the lease and logs it.

use smoltcp::iface::{Interface, SocketSet};
use smoltcp::wire::IpCidr;

use crate::iface::dhcp::types::ConfiguredLease;
use crate::iface::dhcp::{
    emit_dns_marker, emit_lease_marker, emit_status_selfcheck, install_dns_socket,
};
use crate::state::{self, DnsSockets, Lease};

pub fn handle_configured(
    iface: &mut Interface,
    sockets: &mut SocketSet<'static>,
    dns_slot: &mut DnsSockets,
    cfg: ConfiguredLease,
) {
    iface.update_ip_addrs(|addrs| {
        addrs.clear();
        let _ = addrs.push(IpCidr::Ipv4(cfg.address));
    });
    if let Some(r) = cfg.router {
        let _ = iface.routes_mut().add_default_ipv4_route(r);
    }
    for old in dns_slot.iter_mut().filter_map(Option::take) {
        sockets.remove(old);
    }
    let ip = cfg.address.address().octets();
    let prefix = cfg.address.prefix_len();
    let gw = match cfg.router {
        Some(r) => r.octets(),
        None => [0u8; 4],
    };
    let dns = cfg.dns[0];
    emit_lease_marker::emit_lease_marker(ip, prefix, gw);
    state::set_lease(Some(Lease { ip, prefix, gw, dns, secs: 0, bound: true }));
    // Every server the lease names gets its own socket, so a lookup can ask
    // them all and one server down does not fail it.
    for (slot, server) in dns_slot.iter_mut().zip(cfg.dns) {
        *slot = install_dns_socket::install_dns_socket(sockets, server);
    }
    emit_dns_marker::emit_dns_marker(&cfg.dns);
    emit_status_selfcheck::emit_status_selfcheck();
}
