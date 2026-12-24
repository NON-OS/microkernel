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

//! A pointer post the kernel's queue refuses is never dropped unsaid: the
//! first refusal of a run says so in the driver's words, the next ones are
//! counted, not each said, and the line of a run's end fits the console line
//! whole. The run is the driver's, shared with every test thread that posts,
//! so a test reads only what its own thread says; how a run ends is the rule
//! the touchpad's proofs hold (i2c_hid_proofs drop_tests).

use nonos_libc::{logged, posted, refuse_posts};

use crate::packet::{Motion, Packet};
use crate::post::Pointer;
use crate::say;

const POST: &str = include_str!("../../../capsule_driver_vmmouse/src/post.rs");

fn lines_with(text: &str) -> Vec<String> {
    logged().into_iter().filter(|l| l.contains(text)).collect()
}

#[test]
fn a_refused_post_is_said_once_for_its_run() {
    let mut p = Pointer::default();
    let before = lines_with("pointer input is being dropped").len();
    let _ = posted();
    refuse_posts(4);
    for i in 0..4 {
        p.post(Packet { buttons: 0, motion: Motion::Rel(i + 1, 1), wheel: 0 });
    }
    assert!(posted().is_empty(), "nothing went through");
    let began = lines_with("pointer input is being dropped");
    assert!(began.len() > before, "the run is said");
    // Another thread may end the run between two refusals and the next one
    // begin a run of its own; never a line for each drop.
    assert!(began.len() - before < 4, "a line for the run, not one per drop: {began:?}");
    assert!(began.iter().all(|l| l.starts_with("driver.vmmouse: ")));
}

#[test]
fn the_end_of_a_run_is_said_whole() {
    say::dropped(u64::MAX, u64::MAX);
    let end = lines_with("gets through again");
    let last = end.last().expect("said");
    assert!(last.ends_with("a click gone missing\n"), "cut short: {last:?}");
    assert!(last.contains(&format!("; {} events were dropped ({} since", u64::MAX, u64::MAX)));
}

#[test]
fn every_post_is_counted() {
    assert!(POST.contains("let ok = input_event_post(&ev) >= 0;\n    crate::dropped::note(ok);"));
}
