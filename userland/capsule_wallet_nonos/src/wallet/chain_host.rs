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

//! Which RPC host each network asks now, and moving on from one that failed.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::{current, picked, COUNT};

/* Which of the hosts of each network is asked now, by its place in `rpcs`. */
static HOST: [AtomicUsize; COUNT] = [const { AtomicUsize::new(0) }; COUNT];

fn slot() -> &'static AtomicUsize {
    &HOST[usize::from(picked())]
}

/// The RPC host the requests of the picked network go to now.
pub fn rpc_host() -> &'static str {
    let hosts = current().rpcs;
    hosts.get(slot().load(Ordering::Relaxed) % hosts.len().max(1)).copied().unwrap_or("")
}

/// Another host of the picked network than `host`, the next after it in
/// `rpcs`; None when the network has no other.
pub fn rpc_other(host: &str) -> Option<&'static str> {
    let hosts = current().rpcs;
    let at = hosts.iter().position(|h| *h == host).unwrap_or(0);
    (1..=hosts.len())
        .filter_map(|k| hosts.get((at + k) % hosts.len()))
        .copied()
        .find(|h| *h != host)
}

/// `host` failed a request: the next one is asked from now on. Only when it
/// is still the one asked, so two requests that failed on it move one place.
/// True when the host changed.
pub fn rpc_failed(host: &str) -> bool {
    let hosts = current().rpcs;
    let at = slot().load(Ordering::Relaxed);
    if hosts.len() < 2 || hosts.get(at % hosts.len()) != Some(&host) {
        return false;
    }
    slot()
        .compare_exchange(at, (at + 1) % hosts.len(), Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
}
