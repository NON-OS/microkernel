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

//! The place of a child asked again by its install
//! (from_vfs/load/child_kept.rs). Parent 7 has 63 live children, one under
//! its bound of 64. Spawn A, of thread 70, holds a place; thread 70 is
//! killed and runs on, and its teardown gives the place back; spawn B, of
//! thread 71, holds the place again. Each order of the teardown against the
//! install of A leaves at most 64 children live.

use super::child_bounds::refused;
use super::child_kept::Placed;
use super::child_pending::Pending;
use super::child_place::{reserve, Asker, Hold, Refused};
use spin::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

/// Parent 7 as its spawns see it: the live children in the process table,
/// and whether each thread is torn down.
pub(super) struct Parent {
    pub(super) table: Mutex<Pending>,
    pub(super) live: AtomicUsize,
    pub(super) dead: [AtomicBool; 2],
}

impl Parent {
    pub(super) fn new(live: usize) -> Self {
        let dead = [AtomicBool::new(false), AtomicBool::new(false)];
        Self { table: Mutex::new(Pending::new()), live: AtomicUsize::new(live), dead }
    }

    /// A place for a child of 7, by thread `70 + t`, as child_limits.rs asks.
    pub(super) fn reserve(&self, t: usize) -> Result<Hold<'_>, Refused> {
        let who = Asker { parent: 7, thread: 70 + t as u32 };
        let alive = || !self.dead[t].load(SeqCst);
        reserve(&self.table, who, alive, || self.live.load(SeqCst), |n| refused(n, 1, false))
    }

    /// The teardown of thread `70 + t`: the zombie state, then its places.
    pub(super) fn tear_down(&self, t: usize) {
        self.dead[t].store(true, SeqCst);
        self.table.lock().forget(70 + t as u32);
    }

    /// The child created in the process table, where it counts as live:
    /// the live children now.
    pub(super) fn create(&self) -> usize {
        self.live.fetch_add(1, SeqCst) + 1
    }

    /// The ask of the install (runner/install/place.rs): a child whose place
    /// is not kept is torn down unrun.
    pub(super) fn ask(&self, place: Placed<'_>) -> bool {
        let kept = place.kept();
        if !kept {
            self.live.fetch_sub(1, SeqCst);
        }
        kept
    }
}

#[test]
fn a_teardown_before_the_install_tears_the_child_down() {
    let p = Parent::new(63);
    let a = p.reserve(0).expect("63 live, none held");
    p.tear_down(0);
    let b = p.reserve(1).expect("the place of A is given back");
    assert_eq!(p.create(), 64);
    assert!(p.ask(b.placed()), "B holds its place");
    assert_eq!(p.create(), 65, "A created, one past the bound, unrun");
    assert!(!p.ask(a.placed()), "the place of A was given back");
    assert_eq!(p.live.load(SeqCst), 64);
    drop((a, b));
    assert_eq!(p.table.lock().count(7), 0);
}

#[test]
fn a_teardown_after_the_ask_finds_the_child_counted() {
    let p = Parent::new(63);
    let a = p.reserve(0).expect("63 live, none held");
    p.create();
    assert!(p.ask(a.placed()), "asked before the teardown");
    p.tear_down(0);
    assert_eq!(p.reserve(1).err(), Some(Refused::Bound(64)), "A is live");
    drop(a);
    assert_eq!(p.live.load(SeqCst), 64);
}

#[test]
fn a_teardown_between_the_create_and_the_ask_refuses_both_at_once() {
    let p = Parent::new(63);
    let a = p.reserve(0).expect("63 live, none held");
    p.create();
    p.tear_down(0);
    assert_eq!(p.reserve(1).err(), Some(Refused::Bound(64)), "A is in the table");
    assert!(!p.ask(a.placed()));
    assert_eq!(p.live.load(SeqCst), 63, "A is torn down unrun");
    let b = p.reserve(1).expect("one under the bound again");
    p.create();
    assert!(p.ask(b.placed()));
    assert_eq!(p.live.load(SeqCst), 64);
    assert_eq!(p.reserve(0).err(), Some(Refused::Ended), "A asks no more");
}
