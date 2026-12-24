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

//! The spawn bounds as one core and eight see them (child_place.rs,
//! child_bounds.rs, child_pending.rs): threads of one parent asking many
//! times over are admitted exactly the allowance, 64 for a program and 4
//! for a tool; threads each their own parent are bounded each alone; once
//! every place of the table is held the next is Full; and every place is
//! given back as its hold drops, so the table ends empty.

use super::child_bounds::{refused, MAX_LIVE_CHILDREN, TOOL_CHILDREN};
use super::child_pending::{Pending, PLACES};
use super::child_place::{reserve, Asker, Hold, Refused};
use spin::Mutex;
use std::sync::Barrier;

/// `threads` threads, each asking `asks` times for parent `parent(t)` and
/// keeping each place it is given until all have asked; what each answer
/// was, in total.
fn run(
    table: &Mutex<Pending>,
    threads: u32,
    asks: usize,
    parent: impl Fn(u32) -> u32 + Sync,
    tool: bool,
) -> (usize, usize, usize) {
    let gate = Barrier::new(threads as usize);
    let (parent, gate) = (&parent, &gate);
    let answers: Vec<(usize, usize, usize)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    gate.wait();
                    let who = Asker { parent: parent(t), thread: 1000 + t };
                    let mut held: Vec<Hold<'_>> = Vec::new();
                    let (mut bound, mut full) = (0, 0);
                    for _ in 0..asks {
                        match reserve(table, who, || true, || 0, |n| refused(n, 1, tool)) {
                            Ok(h) => held.push(h),
                            Err(Refused::Bound(_)) => bound += 1,
                            Err(Refused::Full) => full += 1,
                            Err(Refused::Ended) => panic!("a live thread ended"),
                        }
                    }
                    gate.wait();
                    (held.len(), bound, full)
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().expect("a spawn thread")).collect()
    });
    answers.iter().fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2))
}

#[test]
fn one_parent_on_one_core_and_on_eight_is_admitted_its_allowance_exactly() {
    for threads in [1u32, 8] {
        for (tool, allowance) in [(false, MAX_LIVE_CHILDREN), (true, TOOL_CHILDREN)] {
            for _ in 0..20 {
                let table = Mutex::new(Pending::new());
                let asks = allowance * 2 / threads as usize + 3;
                let (admitted, bound, full) = run(&table, threads, asks, |_| 7, tool);
                assert_eq!(admitted, allowance, "{threads} threads, tool {tool}");
                assert_eq!((bound, full), (threads as usize * asks - allowance, 0));
                assert_eq!(table.lock().count(7), 0, "every place is given back");
            }
        }
    }
}

#[test]
fn parents_on_eight_cores_are_bounded_each_alone() {
    for _ in 0..20 {
        let table = Mutex::new(Pending::new());
        let (admitted, bound, full) = run(&table, 8, TOOL_CHILDREN + 5, |t| 100 + t, true);
        assert_eq!((admitted, bound, full), (8 * TOOL_CHILDREN, 8 * 5, 0));
        assert!((0..8).all(|t| table.lock().count(100 + t) == 0));
    }
}

#[test]
fn once_every_place_is_held_the_next_is_full_on_one_core_and_on_eight() {
    for threads in [1u32, 8] {
        let table = Mutex::new(Pending::new());
        // Each thread asks for more than a whole table of its own parents.
        let per = PLACES / threads as usize + MAX_LIVE_CHILDREN;
        let (admitted, _, full) = run(&table, threads, per, move |t| 200 + t, false);
        let most = (threads as usize * MAX_LIVE_CHILDREN).min(PLACES);
        assert_eq!(admitted, most, "{threads} threads");
        if threads as usize * MAX_LIVE_CHILDREN > PLACES {
            assert!(full > 0, "a full table answered other than Full");
        }
        assert!((0..threads).all(|t| table.lock().count(200 + t) == 0));
    }
}
