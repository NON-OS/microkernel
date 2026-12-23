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

//! Reuse after free raced from another core (core::life::close and open,
//! core::objects, under the one lock the kernel holds): process A ends and
//! a new process opens under the same pid and makes a notification, while
//! B, on another core, signals through the copy of A's old notification it
//! still holds, takes the bits and lets the copy go. B's signals reach only
//! the old object, which lives on while B names it even after its maker
//! ends; the new one, on the same pid and slot, has its own id and never
//! sees a bit, and the state stays whole. A freed index that comes back
//! comes back with a new generation (sweep_tests.rs).

use std::sync::{Arc, Barrier, Mutex};
use std::thread;

use super::core_rule::life::{close, open, run, Held};
use super::core_rule::links::rebuild;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::notice::{signal, wait};
use super::core_rule::{Call, SlotRef, KIND_NOTIFICATION};

const A: u32 = 1;
const KA: usize = 0xA000;
const KA2: usize = 0xA100;
const B: u32 = 2;
const KB: usize = 0xB000;
const ROUNDS: usize = 2_000;

/// A's notification at its slot 1, and B holding a copy of it at its slot 1.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KA, 1 << CLASS_IPC, 8);
    open(&mut h, B, KB, 1 << CLASS_IPC, 8);
    make(&mut h, A, KA, KIND_NOTIFICATION, 1).unwrap();
    let k = h.tables[A as usize].slots[1].unwrap();
    h.tables[B as usize].slots[1] =
        Some(super::core_rule::Cap { parent: Some(SlotRef { pid: A, handle: 1 }), ..k });
    rebuild(&mut h.tables);
    h
}

#[test]
fn a_new_process_on_a_reused_pid_never_sees_a_signal_meant_for_the_old() {
    for round in 0..ROUNDS {
        let held = Arc::new(Mutex::new(world()));
        let old = held.lock().unwrap().tables[A as usize].slots[1].unwrap().object;
        let start = Arc::new(Barrier::new(2));
        let ender = {
            let (held, start) = (Arc::clone(&held), Arc::clone(&start));
            thread::spawn(move || {
                start.wait();
                for _ in 0..round % 5 {
                    thread::yield_now();
                }
                let mut g = held.lock().unwrap();
                close(&mut g, A, KA);
                open(&mut g, A, KA2, 1 << CLASS_IPC, 8);
                make(&mut g, A, KA2, KIND_NOTIFICATION, 1).unwrap();
            })
        };
        start.wait();
        for i in 0..20u64 {
            signal(&mut held.lock().unwrap(), B, KB, B, 1, 1 << i).unwrap();
        }
        let mut g = held.lock().unwrap();
        assert_eq!(
            wait(&mut g, B, KB, B, 1, false),
            Ok((1 << 20) - 1),
            "round {round}: B's bits went astray"
        );
        run(&mut g, B, KB, Call::Delete { slot: 1 }).unwrap();
        drop(g);
        ender.join().unwrap();
        let mut g = held.lock().unwrap();
        let new = g.tables[A as usize].slots[1].expect("the new process made its own").object;
        assert_ne!(new, old, "round {round}: the new process was handed the old object");
        assert_eq!(
            wait(&mut g, A, KA2, A, 1, false),
            Ok(0),
            "round {round}: a signal reached the new object"
        );
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "round {round}: {bad:?}");
    }
}
