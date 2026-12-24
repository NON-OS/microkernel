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
//! A boot with no network, cold: the loop sleeps until the next directory
//! A clock that is not right leaves Tor off: every relay is judged by the
//! consensus, and a signed consensus outside its window is refused. The line
//! that refusal leaves says which, in words.

use crate::clock_rule::{outside_window, FLOOR_S};

fn said(now: u64) -> &'static str {
    core::str::from_utf8(outside_window(now)).expect("utf-8")
}

#[test]
fn an_unset_clock_is_said_as_unset() {
    assert!(said(0).starts_with("the clock isn't set, so the Tor directory can't be checked"));
}

#[test]
fn a_clock_before_this_system_was_made_is_said_as_wrong() {
    // 2000-01-01, a board whose battery ran down, and the second before the floor.
    for now in [946_684_800, FLOOR_S - 1] {
        assert!(
            said(now).starts_with("the clock reads a time before this system was made"),
            "{now}"
        );
    }
}

#[test]
fn a_plausible_clock_names_both_causes() {
    let text = said(1_798_000_000);
    assert!(text.contains("the clock is wrong") && text.contains("out of date"), "{text}");
}

#[test]
fn the_floor_is_new_years_day_2026_and_the_lines_are_plain() {
    assert_eq!(FLOOR_S, 1_767_225_600);
    for now in [0, FLOOR_S - 1, FLOOR_S] {
        let text = said(now);
        assert!(text.is_ascii() && !text.chars().any(|c| c.is_ascii_digit()), "{text}");
    }
}

#[test]
fn the_refused_consensus_says_it() {
    let src = include_str!("../../capsule_net_anon/src/manager/dir_verified.rs");
    let at = src.find("Admission::Expired =>").expect("the refusal");
    assert!(src[at..].starts_with(
        "Admission::Expired => {\n            trace::say(super::clock_rule::outside_window(now));"
    ));
}
