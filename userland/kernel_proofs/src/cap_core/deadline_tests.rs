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

//! The timeout of the target calls (core::deadline): 0 polls, u64::MAX
//! never ends, every other timeout rounds up to a whole millisecond so no
//! wait ends early, and a deadline saturates at the end of the clock.

use super::core_rule::deadline::{deadline, Deadline};

#[test]
fn zero_polls_and_the_largest_timeout_never_ends() {
    assert_eq!(deadline(500, 0), Deadline::Poll(500));
    assert_eq!(deadline(500, u64::MAX), Deadline::Never);
}

#[test]
fn a_timeout_rounds_up_to_a_whole_millisecond() {
    assert_eq!(deadline(500, 1), Deadline::At(501));
    assert_eq!(deadline(500, 1_000_000), Deadline::At(501));
    assert_eq!(deadline(500, 1_000_001), Deadline::At(502));
    assert_eq!(deadline(500, 2_500_000), Deadline::At(503));
}

#[test]
fn no_wait_ends_before_the_time_asked() {
    for ns in [1, 999_999, 1_000_000, 7_654_321, u64::MAX - 1] {
        let late_enough =
            matches!(deadline(0, ns), Deadline::At(at) if at as u128 * 1_000_000 >= ns as u128);
        assert!(late_enough, "{ns}");
    }
}

#[test]
fn a_deadline_saturates_at_the_end_of_the_clock() {
    assert_eq!(deadline(u64::MAX - 1, 5_000_000), Deadline::At(u64::MAX));
    assert_eq!(deadline(u64::MAX, u64::MAX - 1), Deadline::At(u64::MAX));
}
