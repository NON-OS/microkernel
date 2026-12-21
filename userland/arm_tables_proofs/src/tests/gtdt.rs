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

use super::build::{gtdt as table, le};
use crate::check::gtdt;
use alloc::vec;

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

#[test]
fn a_gt_block_keeps_each_frame_at_its_offset() {
    let frame = |n: u8, base: u64| {
        [vec![n, 0, 0, 0], le(base, 8), le(base + 0x1000, 8), vec![0; 20]].concat()
    };
    let frames = [frame(0, 0x2A81_0000), frame(1, 0x2A82_0000)].concat();
    let block = [
        vec![0],
        le(20 + frames.len() as u64, 2),
        vec![0],
        le(0x2A80_0000, 8),
        le(2, 4),
        le(20, 4),
        frames,
    ]
    .concat();
    let mut t = table(2, false);
    t[88..96].copy_from_slice(&[le(1, 4), le(96, 4)].concat());
    t.extend(block);
    let g = gtdt(&crate::check::seal(b"GTDT", &t)).expect("a GTDT with one block is read");
    let bases: alloc::vec::Vec<_> = g.blocks[0].frames.iter().map(|f| f.cnt_base).collect();
    assert_eq!(
        (g.blocks[0].cnt_ctl_base, bases),
        (0x2A80_0000, alloc::vec![0x2A81_0000, 0x2A82_0000])
    );
}
