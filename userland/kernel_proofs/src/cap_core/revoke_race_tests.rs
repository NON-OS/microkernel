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

//! A revoke racing another core that uses what it takes back (core::revoke
//! under the one lock the kernel holds): one host thread revokes the root
//! of a notification while another copies and signals through a capability
//! derived from it. Whatever order the lock gives them, no copy outlives
//! the revoke, every use after it is refused, and the state stays whole.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::notice::signal;
use super::core_rule::{Call, KIND_NOTIFICATION};

const P: u32 = 1;
const K: usize = 0xB000;
const ROUNDS: usize = 2_000;
const SLOTS: u32 = 8;

/// P's root notification at slot 1 and a copy derived from it at slot 2.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, SLOTS as usize);
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    let rights = h.tables[P as usize].slots[1].unwrap().rights;
    run(&mut h, P, K, Call::Copy { src: 1, dst: 2, rights }).unwrap();
    h
}

/// Copy slot 2 into slot `to`, clearing it first, and signal through 2.
/// Both are refused once the revoke has run.
fn use_copy(h: &mut Held, to: u32, after: bool) {
    let _ = run(h, P, K, Call::Delete { slot: to });
    let rights = h.tables[P as usize].slots[2].map_or(0, |c| c.rights);
    let copied = run(h, P, K, Call::Copy { src: 2, dst: to, rights });
    let signalled = signal(h, P, K, P, 2, 1);
    if after {
        assert!(copied.is_err() && signalled.is_err(), "used after its revoke");
    }
}

#[test]
fn no_copy_outlives_a_revoke_raced_from_another_core() {
    for round in 0..ROUNDS {
        let held = Arc::new(Mutex::new(world()));
        let done = Arc::new(AtomicBool::new(false));
        let start = Arc::new(Barrier::new(2));
        let revoker = {
            let (held, done, start) = (Arc::clone(&held), Arc::clone(&done), Arc::clone(&start));
            thread::spawn(move || {
                start.wait();
                for _ in 0..round % 7 {
                    thread::yield_now();
                }
                let mut g = held.lock().unwrap();
                run(&mut g, P, K, Call::Revoke { slot: 1 }).unwrap();
                done.store(true, Ordering::SeqCst);
            })
        };
        start.wait();
        for i in 0..40u32 {
            let mut g = held.lock().unwrap();
            let after = done.load(Ordering::SeqCst);
            use_copy(&mut g, 3 + i % (SLOTS - 3), after);
        }
        revoker.join().unwrap();
        let mut g = held.lock().unwrap();
        use_copy(&mut g, 3, true);
        let t = &g.tables[P as usize];
        assert!(t.slots[1].is_some(), "round {round}: the revoked root stays");
        assert!(
            t.slots[2..].iter().all(Option::is_none),
            "round {round}: a copy outlived the revoke"
        );
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "round {round}: {bad:?}");
    }
}
