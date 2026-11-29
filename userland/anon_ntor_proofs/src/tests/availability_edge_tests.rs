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

//! A clock behind the start, the first turn, and a no-path verdict beside a directory.

use super::{cold, with_directory, BEGAN};
use crate::availability_rule::{judge, Availability, Facts, Why, COLD_DEADLINE_SECONDS};

#[test]
fn a_clock_behind_the_start_does_not_underflow() {
    assert_eq!(judge(&cold(BEGAN - 500, None)), Availability::Starting);
    assert_eq!(judge(&with_directory(BEGAN, false, BEGAN + 500)), Availability::Starting);
}

#[test]
fn before_the_first_turn_it_is_starting_whatever_the_clock() {
    let mut f = cold(BEGAN + COLD_DEADLINE_SECONDS * 10, Some(Why::NoAuthority));
    f.began = 0;
    assert_eq!(judge(&f), Availability::Starting);
}

#[test]
fn a_directory_that_expired_while_no_consensus_drew_a_path_says_no_path() {
    let late = BEGAN + 10_800;
    let expired = |last| Facts { last, ..with_directory(late, true, 0) };
    assert_eq!(judge(&expired(Some(Why::NoPath))), Availability::Unavailable(Why::NoPath));
    assert_eq!(judge(&expired(None)), Availability::Unavailable(Why::Stale));
    assert_eq!(
        judge(&expired(Some(Why::NoQuorum))),
        Availability::Unavailable(Why::Stale),
        "a refetch that failed some other way is a stale directory"
    );
}

#[test]
fn a_no_path_verdict_does_not_outlast_a_working_directory() {
    /* The manager clears it when a consensus draws a path (dir_join.rs); a
     * directory in hand is judged on itself, whatever was recorded before. */
    let working = Facts {
        last: Some(Why::NoPath),
        ..with_directory(BEGAN + COLD_DEADLINE_SECONDS + 1, true, 0)
    };
    assert_eq!(judge(&working), Availability::Up);
}
