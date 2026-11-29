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

//! Where a send meets the workbench rule.
//!
//! The registry's two reach checks, by endpoint name (`caller_may_reach`) and
//! by inbox pid (`caller_may_reach_pid`), call in here before anything else,
//! so every named send, call and pid-addressed send passes it, and so does an
//! answer to a call sent back with MkIpcSend, which asks whether its caller
//! is reachable. MkIpcReply and MkIpcReplyTo do not ask: they go back along a
//! request the requester was already allowed to make, under a pending entry
//! used once.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use super::registry;
use super::rule::send;

/// Whether `sender` may send to `receiver`, a process serving `ports`.
pub fn may_reach(sender: u32, receiver: u32, ports: &[u32]) -> bool {
    match labels(sender, receiver) {
        None => true,
        Some((from, to)) => decide(sender, receiver, from, to, ports),
    }
}

/// Whether `sender` may write to `receiver`'s inbox, which every endpoint
/// `receiver` serves is read from. The endpoints are looked up only when one
/// side is in a workbench.
pub fn may_reach_pid(sender: u32, receiver: u32) -> bool {
    match labels(sender, receiver) {
        None => true,
        Some((from, to)) => {
            let ports: Vec<u32> = crate::services::registry::endpoints_of(receiver)
                .into_iter()
                .map(|ep| ep.port)
                .collect();
            decide(sender, receiver, from, to, &ports)
        }
    }
}

/// Both labels, or None when neither side is in a workbench and the rule
/// has nothing to say.
fn labels(sender: u32, receiver: u32) -> Option<(Option<u64>, Option<u64>)> {
    let from = crate::process::core::workbench_of(sender);
    let to = crate::process::core::workbench_of(receiver);
    (from.is_some() || to.is_some()).then_some((from, to))
}

/// The registry's answers, and the decision, `rule::send::may_reach`: a
/// member reaches its own workbench and the ports its workbench allows, and
/// nothing reaches a member of a revoked or vanished workbench.
fn decide(sender: u32, receiver: u32, from: Option<u64>, to: Option<u64>, ports: &[u32]) -> bool {
    let from_record = from.and_then(registry::record);
    let to_record = to.and_then(registry::record);
    let ok = send::may_reach(from, to, from_record.as_ref(), to_record.as_ref(), ports);
    if !ok {
        crate::log::warn!("[IPC-DENY] pid={} to pid {}: workbench rule", sender, receiver);
    }
    ok
}

/// Set once the first workbench is made, and never cleared. Until then no
/// process can carry a label, so a send outside every workbench takes no
/// lookup to be stamped.
static ANY: AtomicBool = AtomicBool::new(false);

pub(super) fn note_created() {
    ANY.store(true, Ordering::Release);
}

/// The stamp a message the current process queues carries: its workbench
/// and that workbench's current generation, or None outside every
/// workbench. A label the registry no longer holds stamps generation 0,
/// which no record has, so the message is never delivered.
pub fn stamp() -> Option<(u64, u64)> {
    if !ANY.load(Ordering::Acquire) {
        return None;
    }
    let pid = crate::process::current_pid()?;
    let id = crate::process::core::workbench_of(pid)?;
    Some((id, registry::record(id).map_or(0, |r| r.generation)))
}

/// Whether a queued message may still be taken: unstamped, or stamped
/// under its workbench's current generation (`rule::send::deliverable`). A
/// revoke or pause moves the generation, so what a member queued before it
/// is dropped at receive rather than delivered.
pub fn current(stamp: Option<(u64, u64)>) -> bool {
    match stamp {
        None => true,
        Some((id, generation)) => {
            registry::record(id).is_some_and(|r| send::deliverable(generation, r.generation))
        }
    }
}

/// What the keyring learns of a process: its workbench's id and identity,
/// and whether the person granted that workbench a forge credential for the
/// host whose hash is given. Outside every workbench, id 0, an identity of
/// zeros and no grant. A paused or revoked workbench holds no grant: its
/// members do not run, and a revoked one's grants are gone.
pub fn standing(pid: u32, host: Option<&[u8; 32]>) -> (u64, [u8; 16], bool) {
    let Some(id) = crate::process::core::workbench_of(pid) else {
        return (0, [0; 16], false);
    };
    let Some(r) = registry::record(id) else {
        return (id, [0; 16], false);
    };
    (id, r.identity, super::rule::record::grant_for(&r, host))
}
