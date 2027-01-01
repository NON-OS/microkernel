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

//! The edges of each partition, and what cannot be placed.

use super::tools_write::touches;
use super::write_window::allows;

const STORE: (u64, u64) = (320, 160);
const PLAN: (u64, u64) = (480, 8);
const DATA: (u64, u64) = (1000, 100);

fn on(lba: u64, bytes: usize) -> bool {
    allows(STORE, PLAN, Some(DATA), lba, bytes)
}

#[test]
fn each_partition_takes_a_write_up_to_its_ends() {
    for (first, sectors) in [STORE, PLAN, DATA] {
        assert!(on(first, sectors as usize * 512), "the whole of {first}");
        assert!(on(first + sectors - 1, 512) && on(first, 0), "the ends of {first}");
        assert!(!on(first, sectors as usize * 512 + 1), "one byte past {first}");
    }
    assert!(!on(319, 512) && !on(319, 1024) && !on(319, 0), "before the store");
    assert!(!on(999, 512) && !on(1100, 512) && !on(1100, 0), "beside the data partition");
}

#[test]
fn a_write_across_two_partitions_that_meet_is_refused() {
    assert!(!on(479, 1024));
}

#[test]
fn what_cannot_be_placed_is_refused() {
    assert!(!on(u64::MAX, 512) && !on(u64::MAX - 1, 4096) && !on(320, usize::MAX));
    let past = (u64::MAX - 1, 8);
    assert!(!allows(past, past, Some(past), u64::MAX - 1, 512), "a partition past 64 bits");
}

#[test]
fn a_disk_without_a_data_partition_is_bounded_by_its_plan_alone() {
    assert!(allows(STORE, PLAN, None, 5000, 512));
    assert!(touches(Some((5000, 1)), 5000, 512));
}
