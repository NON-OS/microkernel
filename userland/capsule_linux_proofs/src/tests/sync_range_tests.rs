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

//! The arguments of sync_file_range (file/sync_range.rs), checked as
//! Linux checks them.

use crate::calls::sync_range::{writes, WAIT_AFTER, WAIT_BEFORE, WRITE};

#[test]
fn the_flags_are_the_linux_bits() {
    assert_eq!((WAIT_BEFORE, WRITE, WAIT_AFTER), (1, 2, 4));
}

#[test]
fn only_write_writes_and_no_flag_is_a_plain_success() {
    assert_eq!(writes(0, 0, 0), Some(false));
    assert_eq!(writes(0, 4096, WAIT_BEFORE), Some(false));
    assert_eq!(writes(0, 4096, WAIT_AFTER), Some(false));
    assert_eq!(writes(0, 4096, WRITE), Some(true));
    assert_eq!(writes(4096, 0, WAIT_BEFORE | WRITE | WAIT_AFTER), Some(true));
}

#[test]
fn a_flag_past_the_three_is_invalid() {
    for bad in [8, 16, 1 << 31, 1 << 40] {
        assert_eq!(writes(0, 0, bad | WRITE), None, "{bad:#x}");
    }
}

#[test]
fn a_negative_or_wrapping_range_is_invalid() {
    assert_eq!(writes(u64::MAX, 0, WRITE), None, "a negative offset");
    assert_eq!(writes(0, u64::MAX, WRITE), None, "a negative length ends below zero");
    assert_eq!(writes(i64::MAX as u64, 1, WRITE), None, "an end past the largest offset");
    assert_eq!(writes(i64::MAX as u64, 0, WRITE), Some(true), "the largest offset itself");
    assert_eq!(writes(1 << 40, 1 << 40, 0), Some(false));
}
