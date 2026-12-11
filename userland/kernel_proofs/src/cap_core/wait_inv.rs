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

//! The wait records in the state of the core: who is inside an endpoint call
//! and who is listed on a notification, as invariants.rs checks them.

use super::core_rule::life::Held;

/// Every way the wait records are broken, pushed onto `out`.
pub fn check(h: &Held, out: &mut Vec<String>) {
    actors(h, out);
    notes(h, out);
}

/// A thread recorded inside an endpoint call is recorded at its own index
/// and is a member of the process whose table it acts on.
fn actors(h: &Held, out: &mut Vec<String>) {
    for (i, a) in h.waits.actor.iter().enumerate() {
        if let Some((t, _)) = a {
            let g = h.ipc.space_of(*t) as usize;
            if *t as usize != i || !h.members.get(g).is_some_and(|m| m.contains(t)) {
                out.push(format!(
                    "thread {t} (at {i}) inside a call for process {g}, not a member"
                ));
            }
        }
    }
}

/// Every listed thread is under exactly the notification its record names.
fn notes(h: &Held, out: &mut Vec<String>) {
    let mut count = 0;
    for (i, list) in h.waits.note.iter().enumerate() {
        for t in list {
            count += 1;
            if !h.members.iter().any(|m| m.contains(t)) {
                out.push(format!("thread {t} waits on notification {i} and is in no process"));
            }
            let rec = h.waits.via.get(*t as usize).copied().flatten();
            if rec.map(|(n, _, _)| n) != Some(i) {
                out.push(format!("thread {t} under notification {i}, its record says {rec:?}"));
            }
        }
    }
    let records = h.waits.via.iter().filter(|v| v.is_some()).count();
    if count != records {
        out.push(format!("{count} listed, {records} wait records"));
    }
}
