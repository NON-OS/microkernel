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

//! Condition 2 of the second review: two to four CPUs draining one dying
//! entry at their ticks own each unit alone; the run is freed once, by the
//! CPU that zeroed its last unit, and nothing is written to it after.

use super::model::World;
use super::model_work::explore;

#[test]
fn two_drains_free_one_dying_run_once() {
    assert!(explore(&|| World::new(48, false, 2, 5)) > 100);
}

#[test]
fn three_drains_free_one_dying_run_once() {
    assert!(explore(&|| World::new(32, false, 3, 3)) > 1_000);
}

#[test]
fn four_drains_free_one_dying_run_once() {
    assert!(explore(&|| World::new(32, false, 4, 2)) > 1_000);
}

#[test]
fn a_drain_frees_a_dying_run_by_one_unit_a_tick() {
    let mut w = World::new(40, false, 0, 0);
    for tick in 1..=3 {
        assert_eq!(w.host.freed(), 0, "freed before tick {tick}");
        super::stage::flow::step_dying(&mut w.host, 0);
    }
    assert_eq!((w.host.freed(), w.host.books.entries()), (1, 0));
    assert_eq!(w.host.lines, vec!["[STAGE] idle free=1000 low=900 entries=0 lost=0"]);
}

// The view of a run (run_view.rs) is lent only for a `Live` entry: once
// `Dying`, the run is for the drain alone to zero and free.
#[test]
fn the_run_is_lent_only_while_its_entry_is_live() {
    use super::stage::flow_call::{claim, pace};
    let mut h = super::host::Host::new();
    let a = super::stage::account::StageAccount::open().expect("a token");
    let call = (super::stage_bounds::Class::Spawn, super::host::pages(48));
    let t = super::stage::flow_take::take(&mut h, 1, &a, call).expect("room");
    assert_eq!(h.books.run_of(&t), None, "no run before the claim");
    assert!(pace(&mut h, &t).is_ok());
    let start = claim(&mut h, &t, 1 << 20, 0).expect("a run");
    assert_eq!(h.books.run_of(&t), Some((start, super::host::pages(48))));
    drop(h.books.make_dying(1));
    assert_eq!(h.books.run_of(&t), None, "a dying run is left to the drain");
}
