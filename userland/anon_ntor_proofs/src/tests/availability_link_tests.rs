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

//! A directory in hand, a link to a guard, and the reason given when either is missing.

use super::{cold, with_directory, BEGAN};
use crate::availability_rule::{
    judge, Availability, Why, COLD_DEADLINE_SECONDS, LINK_DEADLINE_SECONDS,
};

#[test]
fn the_reason_is_the_last_thing_that_went_wrong() {
    let late = BEGAN + COLD_DEADLINE_SECONDS;
    for why in [Why::NetworkDown, Why::NoAuthority, Why::NoQuorum, Why::NoPath] {
        assert_eq!(judge(&cold(late, Some(why))), Availability::Unavailable(why));
    }
}

#[test]
fn a_directory_and_a_link_is_up() {
    assert_eq!(judge(&with_directory(BEGAN + 60, true, 0)), Availability::Up);
}

#[test]
fn a_directory_without_a_link_is_starting_until_the_link_deadline() {
    let since = BEGAN + 40;
    assert_eq!(judge(&with_directory(since, false, since)), Availability::Starting);
    let edge = since + LINK_DEADLINE_SECONDS;
    assert_eq!(judge(&with_directory(edge - 1, false, since)), Availability::Starting);
    assert_eq!(judge(&with_directory(edge, false, since)), Availability::Unavailable(Why::NoGuard));
    assert_eq!(
        judge(&with_directory(edge, false, 0)),
        Availability::Starting,
        "no link wanted yet is not a link missed"
    );
}

#[test]
fn an_expired_directory_is_stale_even_with_a_link() {
    let mut f = with_directory(BEGAN + 10_800, true, 0);
    assert_eq!(judge(&f), Availability::Unavailable(Why::Stale), "valid-until is exclusive");
    f.now -= 1;
    assert_eq!(judge(&f), Availability::Up);
}

#[test]
fn outdated_is_said_at_once_and_wins_over_a_directory_in_hand() {
    let mut f = cold(BEGAN + 1, None);
    f.outdated = true;
    assert_eq!(judge(&f), Availability::Unavailable(Why::Outdated), "no deadline changes it");
    let mut g = with_directory(BEGAN + 60, true, 0);
    g.outdated = true;
    assert_eq!(judge(&g), Availability::Unavailable(Why::Outdated));
}
