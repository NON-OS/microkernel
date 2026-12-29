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

//! A slow op says where its time went in the kernel store (blk/spent.rs):
//! the first call of the boot picks and judges the disk, so a persist whose
//! first write took the seven seconds reads otherwise than one whose writes
//! were each slow.

use super::blk::spent::{begin, line, noted, spent};
use super::blk::store_write::append;
use super::fixture::{image, install, Layout};

#[test]
fn the_first_call_and_the_longest_are_kept_apart_from_the_whole() {
    let mut w = [0; 4];
    for ms in [7_100, 120, 92] {
        w = noted(w, ms);
    }
    assert_eq!(w, [3, 7_312, 7_100, 7_100]);
    let r = [5, 40, 3, 20].into_iter().fold([0; 4], noted);
    assert_eq!(r, [4, 68, 5, 40]);
    assert_eq!(
        line(0x11, (w, r)).as_deref(),
        Some(
            "[VFS] slow op 0011 in the kernel store: 3 writes 7312 ms (first 7100 ms, longest 7100 ms), \
             4 reads 68 ms (first 5 ms, longest 40 ms)\n"
        )
    );
    assert_eq!(
        line(0x11, ([0; 4], [0; 4])),
        None,
        "an op that made no store call says nothing more"
    );
    assert_eq!(noted([1, u64::MAX, 1, 1], 5)[1], u64::MAX, "the whole stops at its top");
}

#[test]
fn a_keep_counts_its_writes_and_reads_from_the_op_on() {
    install(&image(&[], Layout::Installer));
    begin();
    assert_eq!(append("/nonos/consent/local.token", &[7; 32]), Ok(()));
    let (w, r) = spent();
    assert!(w[0] >= 2, "the payload and the table: {w:?}");
    assert!(r[0] >= 1, "the table read first: {r:?}");
}
