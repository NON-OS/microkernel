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

//! The record of frees swallowed under a lend is a fixed array, since it
//! fills inside the free path of the allocator: past RECORD_MAX a free is kept
//! for good, never recorded, and a release still makes every recorded one.

use super::quarantine::lent::{Held, Swallow, Swallowed, FRAME, RECORD_MAX};
use super::quarantine_lent_tests::rec;

#[test]
fn a_full_record_keeps_the_frame_for_good_and_allocates_nothing() {
    let mut held = Held::new();
    held.lent.push((0, (RECORD_MAX as u64 + 1) * FRAME));
    for k in 0..RECORD_MAX as u64 {
        let f = Swallowed { start: k * FRAME, frames: 1, run: false, zero: true };
        assert_eq!(held.swallow(f), Swallow::Recorded);
    }
    let last = Swallowed { start: RECORD_MAX as u64 * FRAME, frames: 1, run: false, zero: true };
    assert_eq!(held.swallow(last), Swallow::Kept, "past the bound: not recorded");
    assert_eq!(rec(&held).len(), RECORD_MAX);
    let back = held.release(0, (RECORD_MAX as u64 + 1) * FRAME);
    assert_eq!(back.len(), RECORD_MAX, "every recorded free is made");
    assert!(!back.contains(&last), "the kept one never comes back");
    assert!(rec(&held).is_empty());
}
