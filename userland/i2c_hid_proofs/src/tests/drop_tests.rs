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

//! Touchpad input the kernel's queue has no room for is never dropped
//! unsaid: the first drop of a run is said, a long run again every
//! SAY_EVERY, and the end of the run with how many were lost, once SETTLE
//! posts in a row have gone through. A queue full now and then is one run.

use nonos_libc::{refuse_posts, take_debug, take_events};

use super::driven::bound;
use crate::input::drop_run::{DropRun, Say, SAY_EVERY, SETTLE};
use crate::input::release_touch_click;

fn steps(run: &mut DropRun, lost: u64, through: bool) -> Say {
    let (next, say) = run.step(lost, through);
    *run = next;
    say
}

#[test]
fn nothing_dropped_is_nothing_said() {
    let mut run = DropRun::new();
    for _ in 0..10_000 {
        assert_eq!(steps(&mut run, 0, true), Say::Nothing);
    }
    assert_eq!(run, DropRun::new());
}

#[test]
fn a_run_is_said_when_it_begins_and_when_it_ends_with_its_count() {
    let mut run = DropRun::new();
    assert_eq!(steps(&mut run, 1, false), Say::Began);
    for _ in 0..4 {
        assert_eq!(steps(&mut run, 1, false), Say::Nothing);
    }
    for _ in 1..SETTLE {
        assert_eq!(steps(&mut run, 0, true), Say::Nothing);
    }
    assert_eq!(steps(&mut run, 0, true), Say::Ended(5));
    assert_eq!(run, DropRun::new());
}

#[test]
fn a_queue_full_now_and_then_is_one_run_not_a_line_each_time() {
    let mut run = DropRun::new();
    let mut said = 0;
    for _ in 0..500 {
        said += usize::from(steps(&mut run, 1, false) != Say::Nothing);
        for _ in 1..SETTLE {
            said += usize::from(steps(&mut run, 0, true) != Say::Nothing);
        }
    }
    assert_eq!(said, 1, "only the beginning");
    assert_eq!(run.lost, 500);
}

#[test]
fn a_long_run_is_said_again_every_say_every_drops() {
    let mut run = DropRun::new();
    let mut many = Vec::new();
    for _ in 0..3 * SAY_EVERY + 5 {
        if let Say::Many(n) = steps(&mut run, 1, false) {
            many.push(n);
        }
    }
    assert_eq!(many, [SAY_EVERY, 2 * SAY_EVERY, 3 * SAY_EVERY]);
    // Many drops counted at once say the count reached, once.
    let mut run = DropRun::new();
    assert_eq!(steps(&mut run, 1, false), Say::Began);
    assert_eq!(steps(&mut run, 5 * SAY_EVERY, false), Say::Many(5 * SAY_EVERY + 1));
}

#[test]
fn a_drop_and_a_post_through_in_one_step_begins_the_run() {
    let mut run = DropRun::new();
    assert_eq!(steps(&mut run, 3, true), Say::Began);
    assert_eq!(run, DropRun { lost: 3, through: 1 });
}

#[test]
fn the_count_does_not_wrap() {
    let mut run = DropRun { lost: u64::MAX - 1, through: 0 };
    assert_eq!(steps(&mut run, 10, false), Say::Nothing);
    assert_eq!(run.lost, u64::MAX);
}

#[test]
fn the_driver_says_the_touchpad_drops_and_counts_them() {
    let (_rig, mut state) = bound();
    let _ = (take_debug(), take_events());
    let failures = state.post_failures;
    refuse_posts(3);
    for _ in 0..3 {
        release_touch_click(&mut state);
    }
    assert_eq!(state.post_failures, failures + 3, "every refused report counted");
    assert!(take_events().is_empty(), "nothing went through");
    let said = take_debug();
    assert_eq!(said.len(), 1, "one line for the run, not one per drop: {said:?}");
    assert!(said[0].contains("touchpad input is being dropped"), "{said:?}");

    for _ in 0..SETTLE {
        release_touch_click(&mut state);
    }
    assert_eq!(take_events().len() as u64, SETTLE);
    let said = take_debug();
    assert_eq!(said.len(), 1, "{said:?}");
    let want = format!("3 reports were dropped ({} since start)", failures + 3);
    assert!(said[0].contains("touchpad input gets through again"), "{said:?}");
    assert!(said[0].contains(&want), "{said:?}");
}
