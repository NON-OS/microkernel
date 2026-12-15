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

//! The orders of kept_tests.rs left to the threads: in each round thread
//! 70 (A) spawns and is killed by another thread while it runs on, and
//! thread 71 (B) spawns at once; parent 7 starts with 63 live children.
//! Without the ask of the install, A installs after B in some rounds, and
//! 65 run.

use super::kept_tests::Parent;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Barrier;

const ROUNDS: usize = 4000;

/// One spawn of thread `70 + t`: the place, the child created, the ask,
/// and the child run when the ask keeps it; the most children running
/// that a spawn saw. Whether the child was refused at the ask.
fn spawn(p: &Parent, t: usize, running: &AtomicUsize, most: &AtomicUsize) -> bool {
    let Ok(hold) = p.reserve(t) else { return false };
    if t == 0 {
        std::thread::yield_now();
    }
    p.create();
    let kept = p.ask(hold.placed());
    if kept {
        most.fetch_max(running.fetch_add(1, SeqCst) + 1, SeqCst);
    }
    drop(hold);
    !kept
}

fn round(most: &AtomicUsize) -> bool {
    let (p, running) = (Parent::new(63), AtomicUsize::new(63));
    let gate = Barrier::new(3);
    let (p, running, gate) = (&p, &running, &gate);
    let refused = std::thread::scope(|s| {
        let a = s.spawn(move || {
            gate.wait();
            spawn(p, 0, running, most)
        });
        s.spawn(move || {
            gate.wait();
            p.tear_down(0);
        });
        s.spawn(move || {
            gate.wait();
            spawn(p, 1, running, most);
        });
        a.join().expect("thread 70")
    });
    assert_eq!(p.live.load(SeqCst), running.load(SeqCst), "a child refused is torn down");
    assert_eq!(p.table.lock().count(7), 0, "every place is given back");
    refused
}

#[test]
fn a_killed_spawn_racing_another_never_passes_the_bound() {
    let most = AtomicUsize::new(0);
    let mut refused = 0;
    for n in 0..ROUNDS {
        refused += usize::from(round(&most));
        assert!(most.load(SeqCst) <= 64, "round {n}: {} children run", most.load(SeqCst));
    }
    eprintln!("{ROUNDS} rounds, the child of A torn down at the ask in {refused}");
}

#[test]
fn a_place_that_outlives_its_hold_is_kept_no_longer() {
    let p = Parent::new(0);
    let a = p.reserve(0).expect("free");
    let placed = a.placed();
    assert!(placed.kept());
    drop(a);
    assert!(!placed.kept(), "a place that outlives its hold is kept no longer");
    let b = p.reserve(0).expect("free again");
    assert!(!placed.kept(), "nor by the place taken after it");
    assert!(b.placed().kept());
}
