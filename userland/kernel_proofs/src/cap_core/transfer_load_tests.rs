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

//! Revoke under load with capabilities in flight (core::rendezvous::send
//! carrying a capability, core::revoke, under the one lock the kernel
//! holds): eight threads of C send S copies of C's notification, eight
//! threads of S receive them, each into a slot of its own it then clears,
//! and another revokes C's root again and again, each time once copies have
//! reached S. At each revoke, in the same locked step, no copy is left in
//! either process, and the state is whole at every revoke and at the end.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::{Call, Cap, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC0AD;
const S: u32 = 2;
const KS: usize = 0x50AD;
const USERS: u32 = 8;
const REVOKES: usize = 300;
/// C: the endpoint of S at 1 (send and grant), its notification at 2, the
/// copy sender u carries at 3 + u. S: its endpoint at 1, receiver u lands
/// at 20 + u.
const ROOT: u32 = 2;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 64);
    open(&mut h, S, KS, 1 << CLASS_IPC, 64);
    for u in 0..USERS {
        join(&mut h, C, KC, 100 + u);
        join(&mut h, S, KS, 200 + u);
    }
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    let ep = Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1 | 4,
        badge: 0,
        parent: None,
        born: 0,
    };
    h.tables[C as usize].slots[1] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    make(&mut h, C, KC, KIND_NOTIFICATION, ROOT).unwrap();
    h
}

/// Copies derived from C's root: in C's sender slots, and landed in S.
fn copies(h: &Held) -> (Vec<u32>, Vec<u32>) {
    let c = (3..3 + USERS).filter(|&s| h.tables[C as usize].slots[s as usize].is_some()).collect();
    let s =
        (20..20 + USERS).filter(|&s| h.tables[S as usize].slots[s as usize].is_some()).collect();
    (c, s)
}

fn sender(h: &mut Held, u: u32) {
    let slot = 3 + u;
    if h.tables[C as usize].slots[slot as usize].is_none() {
        let rights = h.tables[C as usize].slots[ROOT as usize].map_or(0, |k| k.rights);
        let _ = run(h, C, KC, Call::Copy { src: ROOT, dst: slot, rights });
    }
    let _ = send(h, C, KC, 100 + u, 1, Msg::EMPTY, false, slot);
}

/// One turn of receiver u; `waiting` is whether it is blocked in a receive.
fn receiver(h: &mut Held, u: u32, waiting: &mut bool, n: u64) {
    let (tid, land) = (200 + u, 20 + u);
    if *waiting {
        let p = if n % 7 == 0 { give_up(h, S, KS, tid) } else { poll(h, S, KS, tid) };
        *waiting = p == Polled::Pending;
        return;
    }
    if n % 3 == 0 && h.tables[S as usize].slots[land as usize].is_some() {
        let _ = run(h, S, KS, Call::Delete { slot: land });
    }
    if h.tables[S as usize].slots[land as usize].is_none() {
        *waiting = receive(h, S, KS, tid, 1, land).is_ok_and(|w| w.now == Now::Wait);
    }
}

#[test]
fn a_revoke_under_capabilities_in_flight_leaves_no_copy_at_once() {
    let held = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let mut threads = Vec::new();
    for u in 0..USERS {
        let (h1, s1) = (Arc::clone(&held), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            while !s1.load(Ordering::Relaxed) {
                sender(&mut h1.lock().unwrap(), u);
            }
        }));
        let (h2, s2) = (Arc::clone(&held), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let (mut waiting, mut n) = (false, 0u64);
            while !s2.load(Ordering::Relaxed) {
                receiver(&mut h2.lock().unwrap(), u, &mut waiting, n);
                n += 1;
            }
            if waiting {
                give_up(&mut h2.lock().unwrap(), S, KS, 200 + u);
            }
        }));
    }
    let mut landed = 0;
    for r in 0..REVOKES {
        let until = Instant::now() + Duration::from_millis(50);
        while copies(&held.lock().unwrap()).1.is_empty() && Instant::now() < until {
            thread::yield_now();
        }
        let mut g = held.lock().unwrap();
        landed += usize::from(!copies(&g).1.is_empty());
        run(&mut g, C, KC, Call::Revoke { slot: ROOT }).unwrap();
        assert!(g.tables[C as usize].slots[ROOT as usize].is_some(), "revoke {r}: the root stays");
        let (c, s) = copies(&g);
        assert!(
            c.is_empty() && s.is_empty(),
            "revoke {r}: C slots {c:?}, S slots {s:?} outlived it"
        );
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "revoke {r}: {bad:?}");
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let bad = super::invariants::broken(&held.lock().unwrap());
    assert!(bad.is_empty(), "{bad:?}");
    assert!(
        landed >= REVOKES * 5 / 6,
        "only {landed} of {REVOKES} revokes found copies landed in S"
    );
}
