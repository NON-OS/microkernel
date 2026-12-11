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

//! The gates of a send straight into the inbox of a process, applied to the
//! calling process (peers_check.rs).

use super::held::endpoint_admits;
use super::lookup_service;
use super::peers_check::{caller_owns, caller_peers};
use super::send_rule::writes_inbox;

/// Whether the caller, holding the capability bits `held`, may write
/// straight into `dest` inbox: the gate of every endpoint `dest`
/// serves, since all of them are read from that inbox. A run-time hold that
/// refuses is said as a send by name says it.
pub fn caller_may_write_inbox(dest: u32, held: u64) -> bool {
    let served = super::endpoints_of(dest);
    let gates = served.iter().map(|ep| (ep.name.as_str(), ep.caps_required, ep.held_to.as_deref()));
    if writes_inbox(gates, held, caller_owns) {
        return true;
    }
    let refused = served.iter().find(|ep| {
        ep.held_to.is_some() && !endpoint_admits(&ep.name, ep.held_to.as_deref(), caller_owns)
    });
    if let Some(ep) = refused {
        let pid = crate::process::current_pid().unwrap_or(0);
        let to = ep.held_to.as_deref().unwrap_or("");
        crate::log::warn!(
            "[IPC-DENY] pid={} ipc to pid {}: {} is held to {}",
            pid,
            dest,
            ep.name,
            to
        );
    }
    false
}

/// Whether the caller may send straight to `dest` inbox: only when
/// `dest` serves one of the endpoints on the lists of the caller, the kernel
/// and its signed one (INT-2026-001).
pub fn caller_may_reach_pid(dest: u32) -> bool {
    caller_may_answer_pid(dest) && super::peers_signed::admits_pid(dest)
}

/// Whether the caller may answer a call from `dest`: the kernel lists
/// alone. A signed list bounds the sends a capsule starts, not its replies
/// to the callers it serves, whose inbox the pending call already fixes.
pub fn caller_may_answer_pid(dest: u32) -> bool {
    if let Some(from) = super::peers_check::caller_group() {
        if !crate::security::workbench::gate::may_reach_pid(from, dest) {
            return false;
        }
    }
    let Some(peers) = caller_peers() else {
        return true;
    };
    peers.iter().any(|p| lookup_service(p).is_some_and(|ep| ep.pid == dest))
}
