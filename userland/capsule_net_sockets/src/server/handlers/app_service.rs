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

//! Which optional app a caller is: the one whose service is registered under
//! the caller pid, by `registered` (the service registry), so the rule
//! holds on the host as on the machine. Only a service on the signed peer
//! list of net.sockets is asked about: the kernel refuses a lookup of any
//! other, so asking would only log the refusal, and a caller that could be
//! named by no lookup is no app, as it was when refused.

use nonos_policy_proto::apps::OPTIONAL;

/// The signed peer list of net.sockets, as its Capsule.mk gives it
/// (`CAPSULE_IPC_PEERS`); sockets_proofs holds the two the same.
pub const PEERS: &[&str] = &[
    "app.*",
    "net.anon",
    "net.dns",
    "net.nym",
    "net.socks5",
    "net.tcp",
    "net.udp",
    "nsh.front",
    "policy",
    "power",
    "vfs_pool",
];

/// Whether the list entry `entry` covers `name`, as the kernel reads one:
/// a name, or `root.*` for the root and every name below it.
pub fn covers(entry: &str, name: &[u8]) -> bool {
    match entry.strip_suffix(".*") {
        Some(root) => {
            let root = root.as_bytes();
            name == root || (name.starts_with(root) && name.get(root.len()) == Some(&b'.'))
        }
        None => entry.as_bytes() == name,
    }
}

/// Whether net.sockets may look `name` up.
pub fn listed(name: &[u8]) -> bool {
    PEERS.iter().any(|e| covers(e, name))
}

/// The service of the optional app whose registered pid is `pid`, or None
/// for pid 0 or a caller that is no such app.
pub fn service_of(pid: u32, registered: impl Fn(&[u8]) -> Option<u32>) -> Option<&'static [u8]> {
    if pid == 0 {
        return None;
    }
    OPTIONAL
        .iter()
        .flat_map(|a| a.services.iter().copied())
        .filter(|s| listed(s))
        .find(|s| registered(s) == Some(pid))
}
