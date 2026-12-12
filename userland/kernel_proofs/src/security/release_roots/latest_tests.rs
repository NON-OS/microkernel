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

//! The newest sealed list, as the setup wizard reads it (latest.rs):
//! nothing until a seal, nothing again for the generation it last wrote,
//! each newer seal once, and never an older seal over a newer one.

use super::latest::{keep, latest_since, Latest};
use super::sealed::SEALED_LEN;

fn newer(written: u64) -> Option<([u8; SEALED_LEN], u64)> {
    match latest_since(written) {
        Latest::Newer(list, generation) => Some((list, generation)),
        Latest::Unchanged => None,
    }
}

#[test]
fn the_kept_list_reads_unchanged_until_sealed_then_once_per_generation() {
    // One test, since the list is one static for the whole boot.
    assert!(newer(0).is_none(), "a list read before any seal");
    keep([7; SEALED_LEN], 4);
    assert_eq!(newer(0), Some(([7; SEALED_LEN], 4)));
    assert!(newer(4).is_none(), "the list written last read again");
    keep([9; SEALED_LEN], 5);
    assert_eq!(newer(4), Some(([9; SEALED_LEN], 5)), "a newer seal not read");
    assert!(newer(5).is_none());
    // A seal of an older table that finishes last is not kept over it.
    keep([1; SEALED_LEN], 4);
    assert_eq!(newer(4), Some(([9; SEALED_LEN], 5)), "an older list replaced a newer one");
    assert!(newer(5).is_none());
    // An older generation than the one kept still reads the newest.
    assert_eq!(newer(3).map(|(_, g)| g), Some(5));
}
