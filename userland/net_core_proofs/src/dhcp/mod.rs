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

//! What net.core's DHCP client puts on the wire, how often it asks with no
//! server answering, which offer and ack it takes a lease from, and that an
//! IPv6 network is not heard.

#[cfg(test)]
#[path = "../../../capsule_net_core/src/iface/dhcp/backoff.rs"]
mod backoff;
#[cfg(test)]
mod backoff_tests;
#[path = "../../../capsule_net_core/src/iface/dhcp/create.rs"]
mod create;
#[cfg(test)]
mod device;
// An exchange with the server played by the proofs.
pub mod exchange;
// Frames handed to the stack as its card receives them.
#[cfg(test)]
mod exchange_tests;
pub mod inbound;
#[cfg(test)]
#[path = "../../../capsule_net_core/src/iface/dhcp/install_dns_socket.rs"]
mod install_dns_socket;
#[cfg(test)]
mod ipv6_inbound_tests;
#[cfg(test)]
mod privacy_boot_tests;
#[cfg(test)]
mod quiet_tests;
#[path = "../../../capsule_net_core/src/iface/dhcp/request_list.rs"]
mod request_list;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod v6_tests;
#[cfg(test)]
mod wire;
