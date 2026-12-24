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

//! The room a notification's list of waiters keeps is bounded, not a
//! leak (core::notice and core::room under the one lock the kernel holds,
//! as capabilities::calls waits: the room taken first, then the wait).
//! Eight threads at once, each with a process of its own holding four
//! waiting threads and three notifications, run 12,500 rounds of waits:
//! a waiter lists itself on one of the three, is woken by a signal, or
//! its time runs out and it is unlisted, or the notification it waits on
//! is closed and made again. A list keeps its room after its waiters have
//! gone (waits.rs), but the room it keeps never passes the larger of four
//! and twice the most threads that ever waited on it at once; every
//! listed thread is one whose wait names that list; and the heap, summed
//! over every thread, grows by no more than the tables kept by object
//! index can hold.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::Queue;
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::objects::OBJECTS;
use super::core_rule::room::room_wait;
use super::core_rule::{Call, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const WORKERS: u32 = 8;
const WAITERS: u32 = 4;
const NOTES: u32 = 3;
const ROUNDS: usize = 12_500;

fn p(w: u32) -> u32 {
    1 + w
}
fn key(w: u32) -> usize {
    0xA000 + w as usize
}
fn waiter(w: u32, j: u32) -> u32 {
    100 + w * 8 + j
}

/// As death_leak_tests: every table by object index, at every index of
/// the pool, and a quarter more.
fn pool_bound() -> i64 {
    use std::mem::size_of;
    let per_index = size_of::<u64>()
        + size_of::<u8>()
        + size_of::<bool>()
        + size_of::<u32>()
        + size_of::<u32>()
        + size_of::<Queue>()
        + size_of::<u64>()
        + size_of::<Vec<u32>>()
        + 4 * size_of::<u32>();
    (OBJECTS * per_index * 5 / 4) as i64
}

struct World {
    h: Held,
    /// The most threads waiting at once on each object index.
    peak: Vec<usize>,
    rng: [u64; WORKERS as usize],
    faults: Vec<String>,
}

impl World {
    fn next(&mut self, w: u32) -> u64 {
        let r = &mut self.rng[w as usize];
        *r ^= *r << 13;
        *r ^= *r >> 7;
        *r ^= *r << 17;
        *r
    }

    /// The threads waiting on each index now, by what their waits name,
    /// and the peak kept up to date.
    fn count(&mut self) {
        let mut now = vec![0usize; self.h.waits.note.len()];
        for v in self.h.waits.via.iter().flatten() {
            if v.0 < now.len() {
                now[v.0] += 1;
            }
        }
        if self.peak.len() < now.len() {
            self.peak.resize(now.len(), 0);
        }
        for (i, n) in now.iter().enumerate() {
            self.peak[i] = self.peak[i].max(*n);
            let listed = self.h.waits.note[i].len();
            if listed != *n {
                self.faults.push(format!("index {i}: {listed} listed, {n} waits name it"));
            }
        }
    }
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    for w in 0..WORKERS {
        open(&mut h, p(w), key(w), 1 << CLASS_IPC, 8);
        for j in 0..WAITERS {
            join(&mut h, p(w), key(w), waiter(w, j));
        }
        for s in 1..=NOTES {
            make(&mut h, p(w), key(w), KIND_NOTIFICATION, s).unwrap();
        }
    }
    let rng = core::array::from_fn(|w| 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(w as u64 + 1));
    World { h, peak: Vec::new(), rng, faults: Vec::new() }
}

/// One round of worker `w`.
fn round(g: &mut World, w: u32) {
    let (g_, k) = (p(w), key(w));
    let r = g.next(w);
    let j = (r % u64::from(WAITERS)) as u32;
    let s = 1 + ((r >> 8) % u64::from(NOTES)) as u32;
    let t = waiter(w, j);
    match (r >> 16) % 8 {
        0..=3 => {
            // A wait, as calls::wait makes it: the room first.
            if g.h.waits.via.get(t as usize).is_some_and(|v| v.is_some()) {
                return;
            }
            if !room_wait(&mut g.h, g_, t, s) {
                g.faults.push(format!("worker {w}: no room for a wait with no limit on the heap"));
                return;
            }
            match wait(&mut g.h, g_, k, t, s, true) {
                Ok(0) => {}
                Ok(_) => g.h.waits.unlist(t),
                Err(e) => g.faults.push(format!("worker {w}: a wait refused {e:?}")),
            }
        }
        4..=5 => {
            let _ = signal(&mut g.h, g_, k, waiter(w, 0), s, 1);
        }
        6 => {
            // The time of waiter j runs out.
            g.h.waits.unlist(t);
        }
        _ => {
            // The notification is closed and made again.
            run(&mut g.h, g_, k, Call::Delete { slot: s }).unwrap();
            drop(released(&mut g.h));
            make(&mut g.h, g_, k, KIND_NOTIFICATION, s).unwrap();
        }
    }
    g.count();
}

#[test]
fn a_list_of_waiters_keeps_no_more_room_than_its_busiest_moment_called_for() {
    let world = Arc::new(Mutex::new(world()));
    let bytes = live_bytes();
    let workers: Vec<_> = (0..WORKERS)
        .map(|w| {
            let world = Arc::clone(&world);
            thread::spawn(move || {
                let bytes = live_bytes();
                for n in 0..ROUNDS {
                    round(&mut world.lock().unwrap(), w);
                    if n % 4 == 0 {
                        thread::yield_now();
                    }
                }
                live_bytes() - bytes
            })
        })
        .collect();
    let mut grown: i64 = workers.into_iter().map(|t| t.join().unwrap()).sum();
    grown += live_bytes() - bytes;
    let g = world.lock().unwrap();
    assert!(
        g.faults.is_empty(),
        "{} faults, the first: {:?}",
        g.faults.len(),
        &g.faults[..g.faults.len().min(5)]
    );
    let mut used = 0;
    for (i, list) in g.h.waits.note.iter().enumerate() {
        let peak = g.peak.get(i).copied().unwrap_or(0);
        let bound = (2 * peak).max(4);
        assert!(
            list.capacity() <= bound,
            "index {i}: room for {} waiters, the most ever was {peak}",
            list.capacity()
        );
        used += usize::from(peak > 0);
    }
    assert!(used > 3 * WORKERS as usize, "only {used} lists ever had a waiter");
    assert!(g.peak.iter().any(|&n| n >= 2), "no list ever had two waiters at once");
    let bad = super::invariants::broken(&g.h);
    assert!(bad.is_empty(), "{bad:?}");
    assert!(grown <= pool_bound(), "the heap grew {grown} bytes, past {}", pool_bound());
}
