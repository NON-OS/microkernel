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

//! What must hold of the state of the core after every step, whatever came
//! before: the checks the random-sequence test (walk_tests.rs) applies.

use std::collections::BTreeSet;

use super::core_rule::ipc::{ix, TState, NO_TABLE};
use super::core_rule::life::Held;

/// Every way the state is broken, empty when it is whole.
pub fn broken(h: &Held) -> Vec<String> {
    let mut out = Vec::new();
    queues(h, &mut out);
    replies(h, &mut out);
    actors(h, &mut out);
    notes(h, &mut out);
    objects(h, &mut out);
    spaces(h, &mut out);
    super::index_inv::check(&h.tables, &mut out);
    out
}

/// A thread acts on the table of its own process and no other: every
/// running pid of a process with an open table acts on that table, which
/// that process opened; every other thread acts on no table (`NO_TABLE`), so
/// a reused tid never inherits the table of its predecessor.
fn spaces(h: &Held, out: &mut Vec<String>) {
    for (t, &s) in h.ipc.space.iter().enumerate() {
        let home = h.members.iter().enumerate().find(|(g, m)| h.tables[*g].live && m.contains(&(t as u32)));
        match home {
            Some((g, _)) if s as usize != g || !h.owned(g as u32, h.owners[g]) => {
                out.push(format!("thread {t} of process {g} acts on table {s}"))
            }
            Some(_) => {}
            None if s != NO_TABLE => out.push(format!("thread {t} has ended and still acts on table {s}")),
            None => {}
        }
    }
}

/// Each queue a list from head to tail without a cycle, every pid on it
/// blocked on that endpoint, and every blocked pid on its endpoint queue
/// exactly once.
fn queues(h: &Held, out: &mut Vec<String>) {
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
            let held = h.tables.get(s).and_then(|x| x.slots.get(*slot as usize)).is_some_and(|k| k.is_some());
            if !held {
                out.push(format!("pid {p} blocked through its slot {slot}, which is empty"));
            }
        }
    }
}

/// A server owes a reply only to a caller waiting for it from that server,
/// and a caller waits only on a server that owes it one.
fn replies(h: &Held, out: &mut Vec<String>) {
    for (c, t) in h.ipc.th.iter().enumerate() {
        if let TState::ReplyWait { server } = t {
            if h.ipc.reply_to.get(*server as usize) != Some(&Some(c as u32)) {
                out.push(format!("pid {c} waits on pid {server}, which owes it nothing"));
            }
        }
    }
    for (s, r) in h.ipc.reply_to.iter().enumerate() {
        if let Some(c) = r {
            if h.ipc.th.get(*c as usize) != Some(&TState::ReplyWait { server: s as u32 }) {
                out.push(format!("pid {s} owes pid {c} a reply it does not wait for"));
            }
        }
    }
}

/// A thread recorded inside an endpoint call is recorded at its own index
/// and is a member of the process whose table it acts on.
fn actors(h: &Held, out: &mut Vec<String>) {
    for (i, a) in h.waits.actor.iter().enumerate() {
        if let Some((t, _)) = a {
            let g = h.ipc.space_of(*t) as usize;
            if *t as usize != i || !h.members.get(g).is_some_and(|m| m.contains(t)) {
                out.push(format!("thread {t} (at {i}) inside a call for process {g}, not a member"));
            }
        }
    }
}

/// Every listed thread is under exactly the notification the map names.
fn notes(h: &Held, out: &mut Vec<String>) {
    let mut count = 0;
    for (i, list) in h.waits.note.iter().enumerate() {
        for t in list {
            count += 1;
            if !h.members.iter().any(|m| m.contains(t)) {
                out.push(format!("thread {t} waits on notification {i} and is in no process"));
            }
            if h.waits.listed.get(t) != Some(&i) {
                out.push(format!("thread {t} under notification {i}, the map says {:?}", h.waits.listed.get(t)));
            }
        }
    }
    if count != h.waits.listed.len() {
        out.push(format!("{count} listed, the map has {}", h.waits.listed.len()));
    }
    if !h.waits.listed.keys().eq(h.waits.via.keys()) {
        out.push(format!("listed {:?}, but the slots waited through are {:?}", h.waits.listed, h.waits.via));
    }
}

/// Every capability names an object in use.
fn objects(h: &Held, out: &mut Vec<String>) {
    for (p, t) in h.tables.iter().enumerate() {
        for k in t.slots.iter().flatten() {
            if !h.objects.in_use(ix(k.object)) {
                out.push(format!("pid {p} holds object {:#x}, not in use", k.object));
            }
        }
    }
}
