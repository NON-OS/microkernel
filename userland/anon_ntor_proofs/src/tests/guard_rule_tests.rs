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
//! When failed dials give up on the guard: never for a dial net.core had no
//! network for, and after three for any other.

use crate::guard_rule::{after_failure, exhausted, GUARD_ATTEMPTS};

#[test]
fn three_dials_with_no_network_keep_the_guard() {
    let mut failures = 0;
    for _ in 0..3 {
        failures = after_failure(failures, true);
    }
    assert_eq!(failures, 0);
    assert!(!exhausted(failures));
}

#[test]
fn three_real_refusals_still_drop_the_guard() {
    let mut failures = 0;
    for _ in 0..3 {
        assert!(!exhausted(failures));
        failures = after_failure(failures, false);
    }
    assert_eq!(GUARD_ATTEMPTS, 3);
    assert!(exhausted(failures));
}

#[test]
fn no_network_between_refusals_neither_adds_nor_forgives() {
    let mut failures = after_failure(0, false);
    failures = after_failure(failures, true);
    failures = after_failure(failures, false);
    assert_eq!(failures, 2);
    assert!(exhausted(after_failure(failures, false)));
    assert_eq!(after_failure(u8::MAX, false), u8::MAX);
}
