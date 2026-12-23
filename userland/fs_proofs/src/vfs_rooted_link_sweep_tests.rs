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

//! L1 of the rooted links: the sweep of a full rooted pool, on a clock of
//! its own and one ask a maker, and the reaper that drops every link of an
//! ended maker, stamped or not.

use nonos_libc::{end_pid, take_alive_asks};

use super::reap::{reap_if_due, reap_now};
use super::rooted_link_budget_tests::{fill, full_pool, run};
use super::rooted_link_store_tests::{at, store, R};
use crate::store::rooted::budget::RUN_LINKS;
use crate::store::CallerRoot::Unrooted;
use crate::store::StoreError::Full;

#[test]
fn a_full_pool_sweeps_once_a_gap_on_its_own_clock() {
    let mut s = store();
    full_pool(&mut s);
    reap_if_due(&mut s);
    assert!(take_alive_asks() > 0, "the reaper ran, on its own clock");
    end_pid(14);
    let fifth = run(&mut s, 5);
    assert_eq!(s.make_link(&format!("{fifth}/l"), "x", 15, &at(&fifth)), Ok(()), "swept");
    assert_eq!(take_alive_asks(), 4, "one ask for each distinct maker");
    let fourth = run(&mut s, 4);
    assert!(s.link_at(&format!("{fourth}/l0")).is_none(), "the run of the ended maker");
    fill(&mut s, &fourth, 16, 0, RUN_LINKS - 1);
    assert_eq!(s.make_link(&format!("{fifth}/m"), "x", 15, &at(&fifth)), Err(Full));
    assert_eq!(take_alive_asks(), 0, "no sweep within the gap");
}

#[test]
fn a_full_pool_of_live_makers_drops_no_link() {
    let mut s = store();
    full_pool(&mut s);
    let fifth = run(&mut s, 5);
    assert_eq!(s.make_link(&format!("{fifth}/l"), "x", 15, &at(&fifth)), Err(Full));
    for n in 1..=4 {
        let run = run(&mut s, n);
        let kept = (0..RUN_LINKS).all(|i| s.link_at(&format!("{run}/l{i}")).is_some());
        assert!(kept, "run {n} keeps every link");
    }
}

#[test]
fn a_run_at_its_bound_is_refused_before_any_sweep() {
    let mut s = store();
    full_pool(&mut s);
    take_alive_asks();
    let first = run(&mut s, 1);
    assert_eq!(s.make_link(&format!("{first}/more"), "x", 11, &at(&first)), Err(Full));
    assert_eq!(take_alive_asks(), 0, "no liveness asked");
}

#[test]
fn the_reaper_drops_every_link_of_an_ended_maker() {
    let mut s = store();
    s.mkdir("/tmp/o", 0).expect("a root outside the trees");
    fill(&mut s, R, 21, 0, 1);
    fill(&mut s, "/tmp/o", 22, 0, 1);
    s.make_link("/tmp/u", "x", 23, &Unrooted).expect("an unrooted link");
    fill(&mut s, R, 24, 1, 1);
    [21, 22, 23].into_iter().for_each(end_pid);
    reap_now(&mut s);
    for gone in [format!("{R}/l0"), "/tmp/o/l0".into(), "/tmp/u".into()] {
        assert!(s.link_at(&gone).is_none(), "{gone}");
    }
    assert!(s.link_at(&format!("{R}/l1")).is_some(), "a live maker keeps its link");
}
