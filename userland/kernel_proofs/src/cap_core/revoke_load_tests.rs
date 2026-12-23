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

//! Revoke under load (core::revoke under the one lock the kernel holds):
//! eight threads of a process each copy the root notification, copy the
//! copy, move and delete it, signal and poll through it, without pause,
//! while another revokes the root again and again, each time once the users
//! hold copies again. At each revoke, in the same locked step, no
//! capability derived from the root is left in any slot, and the state is
//! whole at every revoke and at the end.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::{Call, KIND_NOTIFICATION};

const P: u32 = 1;
const K: usize = 0x10AD;
const USERS: u32 = 8;
const REVOKES: usize = 300;
const ROOT: u32 = 1;
/// A revoke waits for this many copies, or for a moment at most.
const LOADED: usize = 8;

/// The first of the four slots user `u` works in.
fn base(u: u32) -> u32 {
    2 + 4 * u
}

/// The slots other than the root that hold a capability.
fn copies(h: &Held) -> usize {
    h.tables[P as usize].slots[2..].iter().filter(|s| s.is_some()).count()
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 64);
    for u in 0..USERS {
        join(&mut h, P, K, 100 + u);
    }
    make(&mut h, P, K, KIND_NOTIFICATION, ROOT).unwrap();
    h
}

/// One turn of user `u`, the `n`th: whatever the slots it works in hold.
fn turn(h: &mut Held, u: u32, n: u64) {
    let (a, b, c) = (base(u), base(u) + 1, base(u) + 2);
    let tid = 100 + u;
    let rights = h.tables[P as usize].slots[ROOT as usize].map_or(0, |k| k.rights);
    match n % 6 {
        0 => drop(run(h, P, K, Call::Copy { src: ROOT, dst: a, rights })),
        1 => drop(run(h, P, K, Call::Copy { src: a, dst: b, rights })),
        2 => drop(signal(h, P, K, tid, a, 1 << (u + 1))),
        3 => drop(wait(h, P, K, tid, b, false)),
        4 => drop(run(h, P, K, Call::Move { src: b, dst: c })),
        _ => drop(run(h, P, K, Call::Delete { slot: c })),
    }
}

#[test]
fn a_revoke_under_eight_users_leaves_nothing_derived_at_once() {
    let held = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let users: Vec<_> = (0..USERS)
        .map(|u| {
            let (held, stop) = (Arc::clone(&held), Arc::clone(&stop));
            thread::spawn(move || {
                let mut n = u as u64;
                while !stop.load(Ordering::Relaxed) {
                    turn(&mut held.lock().unwrap(), u, n);
                    n += 1;
                }
            })
        })
        .collect();
    let mut loaded = 0;
    for r in 0..REVOKES {
        let until = Instant::now() + Duration::from_millis(50);
        while copies(&held.lock().unwrap()) < LOADED && Instant::now() < until {
            thread::yield_now();
        }
        {
            let mut g = held.lock().unwrap();
            loaded += usize::from(copies(&g) > 0);
            run(&mut g, P, K, Call::Revoke { slot: ROOT }).unwrap();
            let t = &g.tables[P as usize];
            assert!(t.slots[ROOT as usize].is_some(), "revoke {r}: the root stays");
            let left: Vec<usize> = (2..t.slots.len()).filter(|&s| t.slots[s].is_some()).collect();
            assert!(left.is_empty(), "revoke {r}: slots {left:?} outlived it");
            let bad = super::invariants::broken(&g);
            assert!(bad.is_empty(), "revoke {r}: {bad:?}");
        }
    }
    stop.store(true, Ordering::Relaxed);
    for u in users {
        u.join().unwrap();
    }
    let bad = super::invariants::broken(&held.lock().unwrap());
    assert!(bad.is_empty(), "{bad:?}");
    assert!(
        loaded >= REVOKES * 5 / 6,
        "only {loaded} of {REVOKES} revokes found copies to take back"
    );
}
