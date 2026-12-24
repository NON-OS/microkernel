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

//! What a destination on the Privacy page's sent list is, in plain words:
//! this network's router or name server, a request for an address, a
//! frame for every machine on the network, the Nym directory, or simply a
//! machine on this network or outside it. Judged only from the address,
//! the port and the lease this machine holds; nothing is asked to find out.

use nonos_sent_ledger::flow::{Dest, Proto};

use crate::wifi::Lease;

/// The Nym directory, which net.nym reaches by this address alone
/// (`capsule_net_nym/src/directory_sync/live.rs`).
pub const NYM_DIRECTORY: [u8; 4] = [92, 39, 63, 14];

/// What `d` is, with `lease` the address this machine holds, if any.
pub fn what(d: &Dest, lease: Option<&Lease>) -> &'static str {
    let gw = lease.map(|l| l.gw).filter(|g| *g != [0; 4]);
    let dns = lease.map(|l| l.dns).filter(|n| *n != [0; 4]);
    match d.proto {
        Proto::Ether(_) => return "Another kind of frame on this network",
        Proto::Arp if Some(d.addr) == gw => return "Finding this network's router",
        Proto::Arp => return "Finding a machine on this network",
        Proto::Udp if d.port == 67 => return "Asking this network for an address",
        _ => {}
    }
    if d.addr == [255; 4] || d.addr[0] >= 224 {
        return "Every machine on this network";
    }
    if Some(d.addr) == dns && d.port == 53 {
        return "This network's name server";
    }
    if Some(d.addr) == gw {
        return "This network's router";
    }
    if d.addr == NYM_DIRECTORY && d.port == 443 {
        return "The Nym directory";
    }
    if on_network(d.addr) {
        return "A machine on this network";
    }
    "A machine outside this network"
}

/// An address no host on the internet has: private, shared, link-local or
/// loopback.
fn on_network(ip: [u8; 4]) -> bool {
    matches!(ip, [10, ..] | [127, ..] | [192, 168, ..] | [169, 254, ..])
        || (ip[0] == 172 && (16..32).contains(&ip[1]))
        || (ip[0] == 100 && (64..128).contains(&ip[1]))
}
