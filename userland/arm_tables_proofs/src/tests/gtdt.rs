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

//! GTDT by revision: the fixed part and the virtual EL2 timer from revision
//! 3, a watchdog the table counts, and a table shorter than its revision.

use super::build::gtdt as table;
use crate::check::gtdt;

#[test]
fn each_revision_reads_its_fixed_part_and_watchdog() {
    for rev in [2, 3] {
        let g = gtdt(&table(rev, true)).expect("a GTDT of each revision is read");
        assert_eq!((g.el2.gsiv, g.watchdogs.len()), (26, 1));
        assert_eq!(g.virtual_el2.map(|t| t.gsiv), (rev >= 3).then_some(28));
    }
}

#[test]
fn a_table_shorter_than_its_revision_is_not_read() {
    let mut t = table(2, false);
    t[8] = 3;
    assert!(gtdt(&crate::check::seal(b"GTDT", &t)).is_none());
}
