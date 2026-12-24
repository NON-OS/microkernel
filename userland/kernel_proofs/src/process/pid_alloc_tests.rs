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

//! The number a new process or thread is given, by `choose_pid` of
//! src/process/core/table/pid_alloc.rs as it ships, under the lock of the
//! one allocator (pid.rs): never 0, never a number something still holds,
//! the first free one from where the last left off, and after the top of
//! the range 1 again, without 0 or u32::MAX between. A number comes back
//! only once the range has wrapped and nothing holds it; past 65536 held
//! numbers in a row there is none.

#[path = "../../../../src/process/core/table/pid_alloc.rs"]
mod pid_alloc;

use pid_alloc::choose_pid;
use std::collections::HashSet;

#[test]
fn the_first_free_number_from_where_the_last_left_off() {
    assert_eq!(choose_pid(1, |_| false), Some((1, 2)));
    assert_eq!(choose_pid(7, |p| p < 10), Some((10, 11)));
    assert_eq!(choose_pid(0, |_| false), Some((1, 1)), "0 is no number to give");
}

#[test]
fn the_range_wraps_to_1_past_its_top_and_never_gives_0_or_the_last() {
    assert_eq!(choose_pid(u32::MAX - 1, |_| false), Some((u32::MAX - 1, 1)));
    let held = |p: u32| p >= u32::MAX - 3 || p == 1;
    assert_eq!(choose_pid(u32::MAX - 3, held), Some((2, 3)), "past the top, past init");
}

#[test]
fn past_65536_held_numbers_in_a_row_there_is_none() {
    assert_eq!(choose_pid(100, |p| (100..100 + 65_536).contains(&p)), None);
    assert_eq!(choose_pid(100, |p| (100..100 + 65_535).contains(&p)), Some((65_635, 65_636)));
}

#[test]
fn a_run_of_allocations_gives_each_number_once_until_the_range_wraps() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for start in [1u32, 5_000, u32::MAX - 300, u32::MAX - 1] {
        let mut held: HashSet<u32> = HashSet::new();
        let mut next = start;
        for _ in 0..2_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            // Now and then a process ends and gives its number back.
            if x % 3 == 0 {
                if let Some(&p) = held.iter().next() {
                    held.remove(&p);
                }
            }
            let (pid, after) = choose_pid(next, |p| held.contains(&p)).expect("a free number");
            assert!(pid != 0 && pid != u32::MAX, "{pid}");
            assert!(held.insert(pid), "{pid} given while held");
            assert!(after != 0 && after != u32::MAX, "{after}");
            next = after;
        }
    }
}
