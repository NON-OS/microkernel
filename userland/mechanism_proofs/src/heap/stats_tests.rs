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

//! the heap counters of libc as the wrapper drives them: the size is the ceiling
//! init was given (raised by grow) and mapped what is mapped of it, a take raises the peak to at least what is held, and a give takes
//! it back. Values far past the allocations of any test, so the other tests
//! freeing through the wrapper at the same time cannot hide a change.

use super::stats::{gave, grew, raised, reset_peak, sized, stats, took};

const BIG: usize = 1 << 40;

#[test]
fn the_counters_follow_takes_and_gives() {
    sized(4 * BIG, BIG);
    assert_eq!((stats().size, stats().mapped), (4 * BIG, BIG));
    // Growth within the ceiling maps more and leaves the ceiling.
    grew(BIG);
    assert_eq!((stats().size, stats().mapped), (4 * BIG, 2 * BIG));
    // grow (heap/grow.rs) raises the ceiling by the piece it maps.
    raised(BIG);
    assert_eq!((stats().size, stats().mapped), (5 * BIG, 3 * BIG));
    assert!(took(core::ptr::null_mut(), BIG).is_null() && stats().used < BIG);
    let before = stats().used;
    let block = core::ptr::NonNull::<u8>::dangling().as_ptr();
    assert_eq!(took(block, BIG), block);
    assert!(stats().used >= before + BIG / 2 && stats().peak >= BIG);
    gave(BIG);
    assert!(stats().used < BIG);
    reset_peak();
    assert!(stats().peak < BIG);
}
