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

//! Whether a message may go, and whether a queued one may still be taken.
//!
//! A member reaches only its own workbench and the endpoints the person
//! allowed it; nothing reaches a member of a revoked workbench. The lookups
//! (the receiver's label, whether it is on the sender's list, whether the
//! receiver's workbench is revoked) happen outside, so this is the decision
//! alone. `formal/Formal/Workbench.lean` states it as the `send` step's
//! precondition (`maySend`, `revoked_receives_nothing`).

use super::record::{allows, Record};

pub fn may_send(
    sender: Option<u64>,
    receiver: Option<u64>,
    receiver_allowed: bool,
    receiver_revoked: bool,
) -> bool {
    if receiver_revoked {
        return false;
    }
    match sender {
        None => true,
        Some(s) => match receiver {
            Some(r) => r == s || receiver_allowed,
            None => receiver_allowed,
        },
    }
}

/// A message queued under `stamped`, its sender workbench's generation when
/// it was sent, may be taken only while that generation is `current`. A
/// revoke bumps the generation, so a message that passed `may_send` before
/// the revoke and landed after it is dropped at receive, not delivered.
pub fn deliverable(stamped: u64, current: u64) -> bool {
    stamped == current
}

/// The send decision with the registry's answers in hand: `from` and `to`
/// are the sender's and receiver's labels, `from_record` and `to_record`
/// what the registry holds for them, and `ports` the receiver's service
/// ports. A labelled receiver whose workbench the registry no longer holds
/// counts as revoked, and a sender's port is allowed only from a record the
/// registry still holds.
pub fn may_reach(
    from: Option<u64>,
    to: Option<u64>,
    from_record: Option<&Record>,
    to_record: Option<&Record>,
    ports: &[u32],
) -> bool {
    let revoked = match (to, to_record) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(_), Some(r)) => r.revoked,
    };
    let allowed = match (from, from_record) {
        (Some(_), Some(r)) => allows_any(r, ports),
        _ => false,
    };
    may_send(from, to, allowed, revoked)
}

/// Whether the record allows any of `ports`.
pub fn allows_any(r: &Record, ports: &[u32]) -> bool {
    let mut i = 0;
    while i < ports.len() {
        if allows(r, ports[i]) {
            return true;
        }
        i += 1;
    }
    false
}
