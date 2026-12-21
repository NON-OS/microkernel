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

//! Condition 7 of the first review: a stage that faults at a unit in the
//! middle leaves the rest of the run as it was, and every frame of the run
//! is zeroed before the free, on each release path: `finish`, the drain
//! after `orphan`, and the call of the same account that drains its own.
//! The host refuses a free of a run not zeroed whole (host.rs).

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, orphan, step_dying};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

/// A run of `n` frames whose stage faulted partway: never zeroed at the
/// claim, so the frames past the fault hold what they held.
fn staged(h: &mut Host, pid: u32, a: &std::sync::Arc<StageAccount>, n: usize) -> u64 {
    let t = take(h, pid, a, (Class::Open, pages(n))).expect("room");
    assert!(pace(h, &t).is_ok());
    claim(h, &t, 1 << 20, 0).expect("a run")
}

#[test]
fn finish_zeroes_the_whole_run_before_the_free() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 5, &a, (Class::Spawn, pages(100))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    let start = claim(&mut h, &t, 1 << 20, 0).expect("a run");
    finish(&mut h, t);
    let run = &h.runs[&start];
    assert!(run.zeroed.iter().all(|&z| z) && run.frees == 1);
    assert_eq!(h.pauses, 6, "a pause after each unit but the last");
}

#[test]
fn the_drain_zeroes_the_whole_run_of_a_killed_call_before_the_free() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let start = staged(&mut h, 5, &a, 100);
    orphan(&mut h, 5);
    for tick in 0..6 {
        step_dying(&mut h, tick % 2);
        assert_eq!(h.runs[&start].frees, 0, "freed at tick {tick}");
    }
    step_dying(&mut h, 0);
    assert!(h.runs[&start].zeroed.iter().all(|&z| z));
    assert_eq!((h.freed(), h.pauses), (1, 0));
}

#[test]
fn a_call_zeroing_its_own_dying_runs_zeroes_them_whole_before_the_free() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let first = staged(&mut h, 5, &a, 33);
    let second = staged(&mut h, 6, &a, 17);
    orphan(&mut h, 5);
    orphan(&mut h, 6);
    let t =
        take(&mut h, 7, &a, (Class::Open, pages(16))).expect("room once its own runs are freed");
    for start in [first, second] {
        assert!(h.runs[&start].zeroed.iter().all(|&z| z) && h.runs[&start].frees == 1);
    }
    assert_eq!(h.pauses, 3, "a pause after each unit but the last of each run");
    finish(&mut h, t);
}
