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

//! The network spawn plan: `net.core` or the legacy split stack, onion
//! transports, sockets, SOCKS5, `nsh`, proof fetch and lab raw sockets.

mod spawn;
mod spawn_anon;
mod spawn_core;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_dhcp;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_dns;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_ip;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_l2;
mod spawn_legacy_stack;
mod spawn_nsh;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_ntp;
mod spawn_nym;
mod spawn_prove_fetch;
mod spawn_raw;
mod spawn_records;
mod spawn_sockets;
mod spawn_socks5;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_tcp;
#[cfg(not(feature = "nonos-capsule-net-core"))]
mod spawn_udp;

pub(super) use spawn::spawn;
