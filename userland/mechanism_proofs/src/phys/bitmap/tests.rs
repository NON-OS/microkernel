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

use std::panic::{catch_unwind, AssertUnwindSafe};

use super::contiguous::{find_contiguous_free, find_contiguous_high};
use super::count::{count_free_bits, find_first_free, largest_free_run};
use super::range::{clear_bit_range, is_range_allocated, set_bit_range};
use super::view::Bits;

const LEN: usize = 20;
const GUARD: u8 = 0xA5;

/// A 20-bit map in 3 bytes, then a guard byte no access may touch.
fn with_map<R>(f: impl FnOnce(&mut Bits) -> R) -> (R, [u8; 4]) {
    let mut buf = [0u8, 0, 0, GUARD];
    // SAFETY: buf holds LEN.div_ceil(8) = 3 bytes for the map, live and used
    // by nothing else while `bits` is.
    let mut bits = unsafe { Bits::new(buf.as_mut_ptr(), LEN) };
    let r = f(&mut bits);
    (r, buf)
}

#[test]
fn set_test_clear_round_trip_and_stay_in_the_map() {
    let ((), buf) = with_map(|b| {
        for i in [0, 7, 8, 19] {
            b.set(i);
            assert!(b.test(i));
        }
        b.clear(7);
        assert!(!b.test(7) && b.test(8));
    });
    assert_eq!(buf, [0b0000_0001, 0b0000_0001, 0b0000_1000, GUARD]);
}

#[test]
fn an_index_past_the_map_is_refused_before_any_byte_moves() {
    for i in [LEN, LEN + 4, usize::MAX] {
        let (r, buf) = with_map(|b| catch_unwind(AssertUnwindSafe(|| b.set(i))).is_err());
        assert!(r, "set({i}) went through");
        assert_eq!(buf[3], GUARD, "set({i}) wrote past the map");
        let (r, _) = with_map(|b| catch_unwind(AssertUnwindSafe(|| b.test(i))).is_err());
        assert!(r, "test({i}) went through");
    }
}

#[test]
fn a_run_off_the_map_or_overflowing_changes_nothing() {
    let ((), buf) = with_map(|b| {
        assert!(!set_bit_range(b, 18, 3));
        assert!(!set_bit_range(b, 1, usize::MAX));
        assert!(!clear_bit_range(b, 18, 3));
        assert_eq!(is_range_allocated(b, 19, 2), None);
        assert!(set_bit_range(b, 18, 2));
        assert_eq!(is_range_allocated(b, 18, 2), Some(true));
    });
    assert_eq!(buf, [0, 0, 0b0000_1100, GUARD]);
}

#[test]
fn scans_find_runs_and_count_what_is_free() {
    let ((), _) = with_map(|b| {
        assert!(set_bit_range(b, 0, 3) && set_bit_range(b, 8, 1) && set_bit_range(b, 16, 4));
        assert_eq!(count_free_bits(b), LEN - 8);
        assert_eq!(largest_free_run(b), 7);
        assert_eq!(find_contiguous_free(b, 5), Some(3));
        assert_eq!(find_contiguous_high(b, 5), Some(11));
        assert_eq!(find_contiguous_free(b, 8), None);
        assert_eq!(find_first_free(b, 16), Some(3));
        assert_eq!(find_first_free(b, 40), Some(3));
    });
}

#[test]
fn zero_clears_the_map_and_not_the_guard() {
    let mut buf = [0xFFu8, 0xFF, 0xFF, GUARD];
    // SAFETY: as in with_map: three bytes of map, live and unshared.
    let mut bits = unsafe { Bits::new(buf.as_mut_ptr(), LEN) };
    bits.zero();
    assert_eq!(buf, [0, 0, 0, GUARD]);
}
