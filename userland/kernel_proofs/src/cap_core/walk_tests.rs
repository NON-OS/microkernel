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

//! Random sequences of every call the core takes for threads: make, send
//! and call with and without a capability, receive, reply, poll, give up,
//! signal, wait, the table steps, and threads and whole processes ending
//! and new ones taking their pids. After every step the state must be whole
//! (invariants.rs). 2,000 seeds of 400 steps.

use super::core_rule::ipc::{Msg, TState};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send};
use super::core_rule::{Call, Cap, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::invariants::broken;

const PROCS: u32 = 3;
const SLOTS: usize = 8;

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Process `p` (1..=PROCS), its key for generation `gen`, its threads.
struct World {
    h: Held,
    gen: [usize; PROCS as usize + 1],
    shared: [u64; 2],
}

fn key(w: &World, p: u32) -> usize {
    0x1000 * p as usize + w.gen[p as usize]
}

fn threads(p: u32) -> [u32; 3] {
    [p, 10 * p + 1, 10 * p + 2]
}

/// Open process `p` afresh, its threads joined, holding the shared endpoint
/// (all rights) at slot 1 and the shared notification at slot 2.
fn start(w: &mut World, p: u32) {
    w.gen[p as usize] += 1;
    let k = key(w, p);
    open(&mut w.h, p, k, 1 << CLASS_IPC, SLOTS);
    for t in &threads(p)[1..] {
        join(&mut w.h, p, k, *t);
    }
    for (slot, (kind, rights)) in [(KIND_ENDPOINT, 7), (KIND_NOTIFICATION, 3)].into_iter().enumerate() {
        if w.h.objects.in_use(super::core_rule::ipc::ix(w.shared[slot])) {
            let cap = Cap { object: w.shared[slot], kind, class: CLASS_IPC, rights, badge: p as u64, parent: None, born: 0 };
            w.h.tables[p as usize].slots[slot + 1] = Some(cap);
        }
    }
}

fn world() -> World {
    let mut w = World { h: Held::new(0, 0), gen: [0; PROCS as usize + 1], shared: [0; 2] };
    w.gen[1] = 1;
    let k = key(&w, 1);
    open(&mut w.h, 1, k, 1 << CLASS_IPC, SLOTS);
    w.shared[0] = make(&mut w.h, 1, k, KIND_ENDPOINT, 1).unwrap();
    w.shared[1] = make(&mut w.h, 1, k, KIND_NOTIFICATION, 2).unwrap();
    w.h.tables[1].slots[1] = None;
    w.h.tables[1].slots[2] = None;
    w.gen[1] = 0;
    for p in 1..=PROCS {
        start(&mut w, p);
    }
    w
}

fn step(w: &mut World, r: &mut Rng) {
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
            let _ = receive(h, p, k, t, [1, slot][r.next(2)], [0, 1 + r.next(SLOTS - 1) as u32][r.next(2)]);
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
            let _ = run(h, p, k, Call::Copy { src: slot, dst: 1 + r.next(SLOTS - 1) as u32, rights: r.next(8) as u16 });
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

#[test]
fn random_sequences_keep_the_state_whole() {
    for seed in 1..=2_000u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut w = world();
        for n in 0..400 {
            step(&mut w, &mut r);
            let bad = broken(&w.h);
            assert!(bad.is_empty(), "seed {seed}, step {n}: {bad:?}");
        }
    }
}
