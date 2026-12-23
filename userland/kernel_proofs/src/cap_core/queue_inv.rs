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

//! The endpoint queues in the state of the core, as invariants.rs checks
//! them: well formed, and holding exactly the threads blocked on them.

use std::collections::BTreeSet;

use super::core_rule::ipc::{ix, TState};
use super::core_rule::life::Held;

/// Each queue a list from head to tail without a cycle, every pid on it
/// blocked on that endpoint, and every blocked pid on its endpoint queue
/// exactly once.
pub fn check(h: &Held, out: &mut Vec<String>) {
    let mut on = BTreeSet::new();
    for (e, q) in h.ipc.queues.iter().enumerate() {
        let mut at = q.head;
        let mut last = None;
        let mut n = 0;
        while let Some(p) = at {
            n += 1;
            if n > h.ipc.th.len() || !on.insert(p) {
                out.push(format!("queue {e}: pid {p} twice or a cycle"));
                return;
            }
            match h.ipc.th[p as usize] {
                TState::SendBlocked { ep, .. } | TState::RecvBlocked { ep, .. } if ix(ep) == e => {}
                other => out.push(format!("queue {e}: pid {p} is {other:?}")),
            }
            last = at;
            at = h.ipc.next[p as usize];
        }
        if q.tail != last {
            out.push(format!("queue {e}: tail {:?}, list ends at {last:?}", q.tail));
        }
    }
    for (p, t) in h.ipc.th.iter().enumerate() {
        let blocked = matches!(t, TState::SendBlocked { .. } | TState::RecvBlocked { .. });
        if blocked != on.contains(&(p as u32)) {
            out.push(format!("pid {p} is {t:?} and on a queue: {}", on.contains(&(p as u32))));
        }
        // Formal.Cap.cancelGone: no thread stays blocked through a slot
        // that no longer holds a capability.
        if let TState::SendBlocked { h: slot, .. } | TState::RecvBlocked { h: slot, .. } = t {
            let s = h.ipc.space_of(p as u32) as usize;
            let held = h
                .tables
                .get(s)
                .and_then(|x| x.slots.get(*slot as usize))
                .is_some_and(|k| k.is_some());
            if !held {
                out.push(format!("pid {p} blocked through its slot {slot}, which is empty"));
            }
        }
    }
}
