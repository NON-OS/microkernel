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

use super::core_rule::ipc::{ix, TState, NO_TABLE};
use super::core_rule::life::Held;

/// Every way the state is broken, empty when it is whole.
pub fn broken(h: &Held) -> Vec<String> {
    let mut out = Vec::new();
    super::queue_inv::check(h, &mut out);
    replies(h, &mut out);
    super::wait_inv::check(h, &mut out);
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
        let home = h
            .members
            .iter()
            .enumerate()
            .find(|(g, m)| h.tables[*g].live && m.contains(&(t as u32)));
        match home {
            Some((g, _)) if s as usize != g || !h.owned(g as u32, h.owners[g]) => {
                out.push(format!("thread {t} of process {g} acts on table {s}"))
            }
            Some(_) => {}
            None if s != NO_TABLE => {
                out.push(format!("thread {t} has ended and still acts on table {s}"))
            }
            None => {}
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
