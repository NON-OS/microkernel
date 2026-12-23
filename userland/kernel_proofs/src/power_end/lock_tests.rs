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

//! The locks of the way out, each held by a CPU that halted: waited for as
//! ever while the machine runs, given up on and counted while another CPU may
//! still run, taken once none does.

use std::time::{Duration, Instant};

use spin::{Mutex, RwLock};

use super::stop_phase::StopPhase;

/// Held for good: its CPU halted before it could let go.
fn halted_holding<G>(guard: G) {
    std::mem::forget(guard);
}

fn stopping() -> StopPhase {
    let phase = StopPhase::new();
    phase.begin();
    phase
}

fn alone() -> StopPhase {
    let phase = stopping();
    // SAFETY: the one other holder of each lock in these tests forgot its
    // guard and never touches the lock again.
    unsafe { phase.alone() };
    phase
}

#[test]
fn a_running_machine_waits_for_the_holder() {
    static LOCK: Mutex<u32> = Mutex::new(0);
    let phase = StopPhase::new();
    let held = LOCK.lock();
    let took = std::thread::scope(|s| {
        let waits = s.spawn(|| *phase.lock(&LOCK).expect("a running machine never gives up"));
        std::thread::sleep(Duration::from_millis(50));
        assert!(!waits.is_finished(), "it did not wait");
        let mut held = held;
        *held = 7;
        drop(held);
        waits.join().unwrap()
    });
    assert_eq!((took, phase.missed()), (7, 0));
    assert!(!phase.begun() && !phase.is_alone());
}

#[test]
fn while_a_cpu_may_run_a_held_lock_is_given_up_on_in_bounded_time_and_counted() {
    let (phase, mutex, table) = (stopping(), Mutex::new(1), RwLock::new(2));
    halted_holding(mutex.lock());
    halted_holding(table.write());
    let start = Instant::now();
    phase.free(&mutex);
    assert!(phase.lock(&mutex).is_none(), "taken from a CPU that may run");
    assert_eq!(phase.missed(), 1);
    assert!(phase.read(&table).is_none());
    assert_eq!(phase.missed(), 2);
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(phase.begun() && !phase.is_alone());
}

#[test]
fn a_free_lock_is_taken_in_every_phase_and_nothing_is_counted() {
    for phase in [StopPhase::new(), stopping(), alone()] {
        let (mutex, table) = (Mutex::new(1), RwLock::new(2));
        for _ in 0..2 {
            assert_eq!(phase.lock(&mutex).as_deref(), Some(&1));
            assert_eq!(phase.read(&table).as_deref(), Some(&2));
        }
        assert_eq!(phase.missed(), 0);
    }
}

#[test]
fn once_every_cpu_has_halted_each_lock_is_taken_and_served_again() {
    let (phase, mutex, table) = (alone(), Mutex::new(1), RwLock::new(2));
    halted_holding(mutex.lock());
    halted_holding(table.write());
    for _ in 0..3 {
        *phase.lock(&mutex).expect("not taken over") += 1;
        assert_eq!(phase.read(&table).as_deref(), Some(&2));
    }
    assert_eq!((*mutex.lock(), phase.missed()), (4, 0));
    let read = RwLock::new(5);
    halted_holding(read.read());
    assert_eq!(phase.read(&read).as_deref(), Some(&5), "readers do not keep a reader out");
}

#[test]
fn free_opens_a_lock_only_once_alone() {
    let mutex = Mutex::new(());
    halted_holding(mutex.lock());
    for phase in [StopPhase::new(), stopping()] {
        phase.free(&mutex);
        assert!(mutex.is_locked(), "opened under a CPU that runs");
    }
    alone().free(&mutex);
    assert!(mutex.try_lock().is_some());
    let phase = alone();
    phase.begin();
    assert!(phase.is_alone(), "a panic in the wipe goes back to waiting");
}
