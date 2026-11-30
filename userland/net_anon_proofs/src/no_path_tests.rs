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
//! The directory's wait after a whole consensus joined and drew no path: a
//! minute, doubling to half an hour, never at once. The manager's use of it
//! is held in no_path_source_tests.rs.

use crate::no_path_rule::{seconds, FIRST_SECONDS, MOST_SECONDS};

#[test]
fn the_wait_starts_at_a_minute_and_doubles_to_half_an_hour() {
    let waits: Vec<u64> = (1..=7).map(seconds).collect();
    assert_eq!(waits, [60, 120, 240, 480, 960, 1800, 1800]);
    assert_eq!(seconds(1), FIRST_SECONDS);
}

#[test]
fn no_count_of_failed_joins_waits_less_than_a_minute_past_the_ceiling_or_overflows() {
    for failed in (0..=200).chain([u32::MAX - 1, u32::MAX]) {
        let w = seconds(failed);
        assert!((FIRST_SECONDS..=MOST_SECONDS).contains(&w), "{failed}: {w}");
        assert!(seconds(failed.saturating_add(1)) >= w, "{failed}: the wait shrank");
    }
}
