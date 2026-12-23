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

//! The random walk world and its steps, shared by the walk test and the
//! cap_ipc fuzz target: three processes of three threads around one
//! endpoint and one notification, and every call the core takes for
//! threads, each chosen by a `Pick`.

use super::core_rule::ipc::{Msg, TState};
use super::core_rule::life::run;
use super::core_rule::make::make;
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send};
use super::core_rule::{Call, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::walk_world::{key, start, threads, PROCS, SLOTS};
pub use super::walk_world::{world, Pick, World};

pub fn step(w: &mut World, r: &mut impl Pick) {
    let p = 1 + r.next(PROCS as usize) as u32;
    let k = key(w, p);
    let t = threads(p)[r.next(3)];
    let slot = 1 + r.next(SLOTS - 1) as u32;
    let mut m = Msg::EMPTY;
    m.len = 8;
    m.words[0] = r.next(1000) as u64;
    let h = &mut w.h;
    match r.next(19) {
        0 => {
            let _ = make(h, p, k, [KIND_ENDPOINT, KIND_NOTIFICATION][r.next(2)], slot);
        }
        1 | 2 => {
            let _ = send(h, p, k, t, [1, slot][r.next(2)], m, r.next(2) == 0, [0, slot][r.next(2)]);
        }
        3 | 4 => {
            let _ = receive(
                h,
                p,
                k,
                t,
                [1, slot][r.next(2)],
                [0, 1 + r.next(SLOTS - 1) as u32][r.next(2)],
            );
        }
        5 => {
            let _ = reply(h, p, k, t, m);
        }
        6 | 7 => {
            let _ = poll(h, p, k, t);
        }
        8 => {
            let _ = give_up(h, p, k, t);
        }
        9 => {
            let _ = signal(h, p, k, t, 2, 1 << r.next(64));
        }
        10 => {
            let _ = wait(h, p, k, t, 2, true);
        }
        11 => {
            let _ = run(
                h,
                p,
                k,
                Call::Copy {
                    src: slot,
                    dst: 1 + r.next(SLOTS - 1) as u32,
                    rights: r.next(8) as u16,
                },
            );
        }
        12 => {
            let _ = run(h, p, k, Call::Delete { slot });
        }
        13 => {
            let _ = run(h, p, k, Call::Revoke { slot });
        }
        14 => {
            let _ = run(h, p, k, Call::Move { src: slot, dst: 1 + r.next(SLOTS - 1) as u32 });
        }
        15 | 16 => revoke_under_a_waiter(w),
        // A thread of an earlier process at this pid, joining with its key:
        // it must not come to act on the table of the new process.
        17 => join(h, p, k.wrapping_sub(1), 10 * p + 9),
        _ => {
            if leave(h, p, k, t) || !h.owned(p, k) {
                start(w, p);
            }
        }
    }
}

/// The process holding the parent of a capability some other process
/// thread is blocked through revokes it: the case `cancel_gone` is for.
fn revoke_under_a_waiter(w: &mut World) {
    let h = &mut w.h;
    let mut target = None;
    for (pid, t) in h.ipc.th.iter().enumerate() {
        if let TState::SendBlocked { h: slot, .. } | TState::RecvBlocked { h: slot, .. } = t {
            let space = h.ipc.space_of(pid as u32);
            if let Some(Some(k)) = h.tables[space as usize].slots.get(*slot as usize) {
                target = k.parent.filter(|q| q.pid != space).or(target);
            }
        }
    }
    if let Some(q) = target {
        let k = key(w, q.pid);
        let _ = run(&mut w.h, q.pid, k, Call::Revoke { slot: q.handle });
    }
}
