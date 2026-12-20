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

//! The cuts of the main proof again, with one cached sector left half
//! written at each. A drive that writes whole sectors never does this, so
//! it is counted apart: every such cut must still mount, and the cuts whose
//! tree then reads back short of a sector are held to the count measured
//! on 2026-12-20, which may only come down.

use super::tests::every;
use super::volume::one_at_a_time;

/// Cuts of the 11,442 that left a tree that does not read back whole.
const UNREADABLE_MOST: usize = 1239;

#[test]
fn a_torn_sector_leaves_no_more_unreadable_trees_than_measured() {
    let _one = one_at_a_time();
    let (count, failed) = every(true);
    assert_eq!(count, 11_442);
    let not_read = |f: &&String| f.contains(": read: ");
    let other: Vec<&String> = failed.iter().filter(|f| !not_read(f)).collect();
    assert!(
        other.is_empty(),
        "torn cuts that failed past the read: {:#?}",
        &other[..other.len().min(5)]
    );
    println!("{count} torn cuts, {} trees not read back whole", failed.len());
    assert!(
        failed.len() <= UNREADABLE_MOST,
        "{} unreadable, more than {UNREADABLE_MOST}",
        failed.len()
    );
}
