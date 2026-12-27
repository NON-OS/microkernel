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

//! The destinations a development build reaches directly whatever route is
//! chosen: the dev-mirror relay of the host (capsule_linux install/mirror.rs,
//! docs/build/dev-mirror.md) and the RPC of the local test chain, which the
//! boot lane forwards to the node on the host (nonos_route_link devnet.rs,
//! `DEVNET_RPC_AT`), and the lab server of the recon probe, the one stream
//! net.sockets lets leave directly in a recon-lab-route build
//! (capsule_net_sockets lab_route.rs). Each is the loopback of the host
//! behind the user network of QEMU, never the clearnet, so answering them
//! off Direct leaks nothing the route is meant to hide. A release build
//! carries none of these addresses, so it reaches none.

use smoltcp::wire::IpAddress;

/// Whether `remote` and `port` are one of those destinations.
pub fn lane_exempt(remote: IpAddress, port: u16) -> bool {
    dev_mirror(remote, port) || dev_chain(remote, port) || lab_server(remote, port)
}

#[cfg(feature = "dev-mirror")]
fn dev_mirror(remote: IpAddress, port: u16) -> bool {
    remote == IpAddress::Ipv4(smoltcp::wire::Ipv4Address::new(10, 0, 2, 2)) && port == 8080
}

#[cfg(not(feature = "dev-mirror"))]
fn dev_mirror(_remote: IpAddress, _port: u16) -> bool {
    false
}

#[cfg(feature = "devnet")]
fn dev_chain(remote: IpAddress, port: u16) -> bool {
    remote == IpAddress::Ipv4(smoltcp::wire::Ipv4Address::new(10, 0, 2, 100)) && port == 443
}

#[cfg(not(feature = "devnet"))]
fn dev_chain(_remote: IpAddress, _port: u16) -> bool {
    false
}

/// net.sockets lets this stream leave directly (lab_route.rs LAB_AT and
/// LAB_PORT); refused here, the probe heard only that it was not connected.
#[cfg(feature = "recon-lab-route")]
fn lab_server(remote: IpAddress, port: u16) -> bool {
    remote == IpAddress::Ipv4(smoltcp::wire::Ipv4Address::new(10, 0, 2, 2)) && port == 18082
}

#[cfg(not(feature = "recon-lab-route"))]
fn lab_server(_remote: IpAddress, _port: u16) -> bool {
    false
}
