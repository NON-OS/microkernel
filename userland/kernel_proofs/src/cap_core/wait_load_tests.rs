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

//! Revoke under load with waiters listed (core::revoke, then
//! core::notice::released as the kernel runs it after a step that empties
//! slots): eight threads each copy the root notification, wait on their
//! copy (listing themselves) and poll it, while another revokes the root
//! again and again, each time once threads are listed. After each revoke
//! and its release, in the same locked step, no copy is left, every thread
//! that was listed through one is among those to wake and listed no more,
//! and the state is whole.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, wait};
use super::core_rule::{Call, KIND_NOTIFICATION};

const P: u32 = 1;
const K: usize = 0xA1AD;
const USERS: u32 = 8;
const REVOKES: usize = 300;
const ROOT: u32 = 1;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 64);
    for u in 0..USERS {
        join(&mut h, P, K, 100 + u);
    }
    make(&mut h, P, K, KIND_NOTIFICATION, ROOT).unwrap();
    h
}

/// The threads listed on a notification, by thread id.
fn listed(h: &Held) -> Vec<u32> {
    (0..h.waits.via.len() as u32).filter(|&t| h.waits.via[t as usize].is_some()).collect()
}

fn turn(h: &mut Held, u: u32) {
    let (slot, tid) = (2 + u, 100 + u);
    if h.tables[P as usize].slots[slot as usize].is_none() {
        let rights = h.tables[P as usize].slots[ROOT as usize].map_or(0, |k| k.rights);
        let _ = run(h, P, K, Call::Copy { src: ROOT, dst: slot, rights });
    }
    if h.waits.via.get(tid as usize).copied().flatten().is_none() {
        let _ = wait(h, P, K, tid, slot, true);
    }
}

#[test]
fn a_revoke_releases_every_waiter_listed_through_a_copy_at_once() {
    let held = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let users: Vec<_> = (0..USERS)
        .map(|u| {
            let (held, stop) = (Arc::clone(&held), Arc::clone(&stop));
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    turn(&mut held.lock().unwrap(), u);
                }
            })
        })
        .collect();
    let mut loaded = 0;
    for r in 0..REVOKES {
        let until = Instant::now() + Duration::from_millis(50);
        while listed(&held.lock().unwrap()).is_empty() && Instant::now() < until {
            thread::yield_now();
        }
        let mut g = held.lock().unwrap();
        let before = listed(&g);
        loaded += usize::from(!before.is_empty());
        run(&mut g, P, K, Call::Revoke { slot: ROOT }).unwrap();
        let woken = released(&mut g);
        assert!(
            before.iter().all(|t| woken.contains(t)),
            "revoke {r}: listed {before:?}, woken {woken:?}"
        );
        assert!(listed(&g).is_empty(), "revoke {r}: {:?} still listed", listed(&g));
        let left: Vec<usize> = (2..g.tables[P as usize].slots.len())
            .filter(|&s| g.tables[P as usize].slots[s].is_some())
            .collect();
        assert!(left.is_empty(), "revoke {r}: slots {left:?} outlived it");
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "revoke {r}: {bad:?}");
    }
    stop.store(true, Ordering::Relaxed);
    for u in users {
        u.join().unwrap();
    }
    assert!(loaded >= REVOKES * 5 / 6, "only {loaded} of {REVOKES} revokes found threads listed");
}
