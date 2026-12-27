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
//! A radio that did not come up is brought up again after a rest that grows
//! to a bound and never runs out; one whose chip left the bus, or that came
//! up, is not.

use super::again::{retries, Again, AGAIN_FIRST_MS, AGAIN_MAX_MS};
use super::Stage;

#[test]
fn a_failed_start_is_tried_again_with_a_growing_bounded_rest() {
    let mut now = 1_000;
    let mut last = None;
    let mut rests = Vec::new();
    for _ in 0..200 {
        let a = Again::after(now, last);
        assert_eq!(a.at_ms - now, a.rest_ms);
        rests.push(a.rest_ms);
        now = a.at_ms;
        last = Some(a);
    }
    assert_eq!(
        rests[..4],
        [AGAIN_FIRST_MS, AGAIN_FIRST_MS * 2, AGAIN_FIRST_MS * 4, AGAIN_FIRST_MS * 8]
    );
    assert!(rests.windows(2).all(|w| w[1] >= w[0]), "the rest never shrinks");
    assert!(rests.iter().all(|&r| r <= AGAIN_MAX_MS), "and is bounded");
    assert_eq!(*rests.last().unwrap(), AGAIN_MAX_MS, "200 tries in and still trying");
    assert_eq!(Again::after(u64::MAX - 1, last).at_ms, u64::MAX, "the time saturates");
}

#[test]
fn only_a_stage_that_may_pass_is_tried_again() {
    for s in [
        Stage::NotClaimed,
        Stage::FirmwareFailed,
        Stage::NoDma,
        Stage::EfuseFailed,
        Stage::NoStationAddress,
    ] {
        assert!(retries(s));
    }
    assert!(!retries(Stage::Ready), "a radio that came up");
    assert!(!retries(Stage::DeadMmio), "a chip that left the bus");
}

#[test]
fn the_serve_loop_schedules_a_down_radio_and_never_one_that_left_the_bus() {
    use super::radio::Radio;
    use super::run::schedule;
    let first = schedule(&Radio::Down, Stage::FirmwareFailed, None, None).expect("tried again");
    assert_eq!(first.rest_ms, AGAIN_FIRST_MS);
    let second = schedule(&Radio::Down, Stage::NoDma, None, Some(first)).expect("and again");
    assert_eq!(second.rest_ms, AGAIN_FIRST_MS * 2);
    assert_eq!(schedule(&Radio::Down, Stage::DeadMmio, None, Some(second)), None);
}
