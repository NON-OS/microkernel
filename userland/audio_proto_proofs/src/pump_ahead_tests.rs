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

//! The pump's count of what the driver holds (pump_ahead.rs): a period
//! short of the clients' sound waits while the driver holds a period or
//! more, and the count starts again once the driver has run out.

use crate::server::pump_ahead::{Ahead, PAD_BELOW_US, PERIOD_US};

#[test]
fn a_period_is_twenty_one_milliseconds_and_a_third() {
    assert_eq!(PERIOD_US, 21_333);
    assert_eq!(PAD_BELOW_US, PERIOD_US);
}

#[test]
fn a_fresh_stream_holds_nothing_and_may_pad() {
    let a = Ahead::started(1_000);
    assert_eq!(a.held_us(1_000), 0);
    assert!(a.may_pad(1_000));
}

#[test]
fn one_period_written_holds_off_padding_until_it_has_nearly_played() {
    let mut a = Ahead::started(0);
    a.wrote(0);
    assert_eq!(a.held_us(0), PERIOD_US);
    assert!(!a.may_pad(0), "a period held: the clients' sound may still come");
    assert!(a.may_pad(1), "less than a period held");
    for _ in 0..15 {
        a.wrote(0);
    }
    assert!(!a.may_pad(300), "sixteen periods, 341 ms, last past 300 ms");
    assert!(a.may_pad(321));
}

#[test]
fn a_driver_that_ran_out_counts_again_from_the_next_write() {
    let mut a = Ahead::started(0);
    a.wrote(0);
    // A second without sound: the driver played its own silence.
    assert_eq!(a.held_us(1_000), 0);
    a.wrote(1_000);
    assert_eq!(a.held_us(1_000), PERIOD_US, "one period, not one less a second");
    assert!(!a.may_pad(1_000));
}

#[test]
fn a_clock_that_runs_back_reads_as_nothing_played() {
    let mut a = Ahead::started(500);
    a.wrote(500);
    assert_eq!(a.held_us(400), PERIOD_US);
}
