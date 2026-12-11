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

//! A signal racing a wait at its deadline (capabilities::calls::wait): the
//! waiter takes the bits and lists itself in one locked step, then, its
//! deadline passed, unlists itself in a second. A signal landing between
//! the two wakes no one, but its bits stay pending for the next wait. Run
//! on two host threads around the state of the core under one lock, as the
//! kernel holds it, 10,000 times: no bit is lost and no thread stays listed.

use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::KIND_NOTIFICATION;

const P: u32 = 1;
const K: usize = 0xA000;
const WAITER: u32 = 11;
const ROUNDS: u64 = 10_000;

#[test]
fn a_signal_racing_a_wait_at_its_deadline_loses_no_bit() {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 8);
    join(&mut h, P, K, WAITER);
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    let held = Arc::new(Mutex::new(h));
    let start = Arc::new(Barrier::new(2));
    let signaller = {
        let (held, start) = (Arc::clone(&held), Arc::clone(&start));
        thread::spawn(move || {
            for r in 0..ROUNDS {
                start.wait();
                signal(&mut held.lock().unwrap(), P, K, P, 1, 1 << (r % 64)).unwrap();
                start.wait();
            }
        })
    };
    for r in 0..ROUNDS {
        let bit = 1u64 << (r % 64);
        start.wait();
        let raced = wait(&mut held.lock().unwrap(), P, K, WAITER, 1, true).unwrap();
        held.lock().unwrap().waits.unlist(WAITER);
        start.wait();
        let mut g = held.lock().unwrap();
        let next = wait(&mut g, P, K, WAITER, 1, false).unwrap();
        assert_eq!(raced | next, bit, "round {r}: the bit was taken once, by one of the two waits");
        assert_eq!(raced & next, 0, "round {r}: never taken twice");
        assert!(
            g.waits.via.iter().all(Option::is_none) && g.waits.note.iter().all(|n| n.is_empty()),
            "round {r}: still listed"
        );
    }
    signaller.join().unwrap();
}
