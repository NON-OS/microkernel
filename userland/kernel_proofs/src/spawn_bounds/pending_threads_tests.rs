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

//! Threads of one parent spawn at once (from_vfs/load/child_place.rs):
//! each counts the live children and the places held under one lock, so a
//! tool with no live child admits four of sixteen spawns, never more.

use super::child_bounds::refused;
use super::child_pending::Pending;
use super::child_place::{reserve, Asker};
use spin::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;

const THREADS: usize = 16;

/// Sixteen threads of parent 7, a tool, spawn at one barrier; each that is
/// admitted installs its child, and every place is kept to the end.
fn race(live_from_table: bool) -> (usize, usize) {
    let table = Mutex::new(Pending::new());
    let (installed, admitted) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let gate = Barrier::new(THREADS);
    let (table, installed, admitted, gate) = (&table, &installed, &admitted, &gate);
    std::thread::scope(|s| {
        let all: Vec<_> = (0..THREADS as u32)
            .map(|t| {
                s.spawn(move || {
                    gate.wait();
                    let live =
                        || if live_from_table { installed.load(Ordering::SeqCst) } else { 0 };
                    let who = Asker { parent: 7, thread: 70 + t };
                    let hold = reserve(table, who, || true, live, |n| refused(n, 1, true));
                    if hold.is_ok() {
                        admitted.fetch_add(1, Ordering::SeqCst);
                        installed.fetch_add(1, Ordering::SeqCst);
                    }
                    gate.wait();
                    hold.is_ok()
                })
            })
            .collect();
        for t in all {
            t.join().expect("a spawn thread");
        }
    });
    assert_eq!(table.lock().count(7), 0, "every place is given back");
    (admitted.load(Ordering::SeqCst), installed.load(Ordering::SeqCst))
}

#[test]
fn sixteen_threads_of_a_tool_at_once_start_exactly_four_children() {
    for _ in 0..50 {
        assert_eq!(race(false), (4, 4), "the places alone bound the spawns");
        let (admitted, installed) = race(true);
        assert_eq!(admitted, installed);
        assert!((1..=4).contains(&admitted), "{admitted} children of a tool");
    }
}
