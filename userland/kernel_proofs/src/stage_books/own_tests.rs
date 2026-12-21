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

//! Condition 1 of the second review: every interleaving of `finish`,
//! `orphan` and the drain on one entry zeroes its run whole, frees it once,
//! writes nothing after the free, and returns every count to 0 (ADR 0004,
//! teardown page). The thread may also die at any pause of its `finish`.
//! Run on the host over every order of the steps (model.rs), in place of a
//! Kani harness: the books live behind the heap and a spin lock, which the
//! crate mounts for tests alone.

use super::host::{pages, Host};
use super::model::World;
use super::model_work::explore;
use super::stage::account::StageAccount;
use super::stage::entry::State;
use super::stage::flow::{finish, step_dying};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

#[test]
fn finish_orphan_and_one_drain_free_each_run_once() {
    let orders = explore(&|| World::new(48, true, 1, 4));
    assert!(orders > 1_000, "{orders} orders");
}

#[test]
fn finish_orphan_and_two_drains_free_each_run_once() {
    let orders = explore(&|| World::new(32, true, 2, 3));
    assert!(orders > 10_000, "{orders} orders");
}

#[test]
fn a_run_of_one_unit_and_a_run_never_claimed_end_the_same_way() {
    explore(&|| World::new(16, true, 2, 2));
    explore(&|| World::new(1, true, 2, 2));
}

#[test]
fn a_finish_left_alone_frees_its_run_with_a_pause_between_units() {
    let mut w = World::new(48, true, 0, 0);
    w.orphaned = true;
    while !w.enabled().is_empty() {
        w.step(0);
    }
    assert_eq!(w.host.freed(), 1);
    assert_eq!(w.host.books.entries(), 0);
    super::model_work::drained(w);
}

#[test]
fn a_finish_made_dying_at_a_pause_leaves_the_rest_to_the_drain() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(48))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    h.at_pause = Some(Box::new(|b| drop(b.make_dying(1))));
    finish(&mut h, t);
    let e = h.books.slots.iter().flatten().next().expect("the entry");
    assert_eq!((e.state, e.zeroed, h.pauses), (State::Dying, 16, 1));
    step_dying(&mut h, 0);
    step_dying(&mut h, 0);
    assert_eq!((h.freed(), h.books.entries()), (1, 0));
}
