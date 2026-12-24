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

//! A post the kernel's queue refuses is never dropped unsaid: the first
//! refusal of a run says so, and the next ones are counted, not each said.
//! The run is the driver's, shared with every other test thread that posts,
//! so a test reads only what its own thread says; how a run ends is the rule
//! the touchpad's proofs hold (i2c_hid_proofs drop_tests).

use nonos_libc::{logged, posted, refuse_posts, INPUT_KIND_POINTER_REL};

use crate::post::send;

const POST: &str = include_str!("../../../capsule_driver_virtio_input/src/post.rs");

#[test]
fn a_refused_post_is_said_once_for_its_run() {
    let _ = (logged(), posted());
    refuse_posts(5);
    for _ in 0..5 {
        assert!(!send(INPUT_KIND_POINTER_REL, 0, 0, (0, 0), (1, 1)), "the queue is full");
    }
    assert!(posted().is_empty(), "nothing went through");
    let said = logged();
    let began = said.iter().filter(|l| l.contains("input is being dropped")).count();
    // Another thread may end the run between two refusals and the next one
    // begin a run of its own; never a line for each drop.
    assert!((1..5).contains(&began), "a line for the run, not one per drop: {said:?}");
    assert!(said[0].starts_with("driver.virtio_input: "), "{said:?}");
    assert!(send(INPUT_KIND_POINTER_REL, 0, 0, (0, 0), (1, 1)), "room again");
}

#[test]
fn every_post_is_counted() {
    assert!(POST.contains("let ok = input_event_post(&ev) >= 0;\n    crate::dropped::note(ok);"));
}
