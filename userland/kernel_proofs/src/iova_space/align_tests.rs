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

//! IOVA holes carved at a 16 KiB boundary (confine/iova_align.rs): the run
//! starts on the boundary, fits inside the hole, and what is left either
//! side stays a hole in order; fuzzed against a byte map of the space.

use super::iova_align::{align_up, take_aligned_hole};

const UNIT: u64 = 1 << 14;

#[test]
fn an_aligned_run_is_carved_and_the_rest_kept_in_order() {
    let mut holes = vec![(0x1000, 0x3000), (0x5000, 0x10000), (0x20000, 0x30000)];
    assert_eq!(take_aligned_hole(&mut holes, UNIT, UNIT), Some(0x8000));
    assert_eq!(
        holes,
        vec![(0x1000, 0x3000), (0x5000, 0x8000), (0xC000, 0x10000), (0x20000, 0x30000)]
    );
    assert_eq!(take_aligned_hole(&mut holes, 2 * UNIT, UNIT), Some(0x20000));
    assert_eq!(holes.last(), Some(&(0x28000, 0x30000)));
    assert_eq!(take_aligned_hole(&mut holes, 4 * UNIT, UNIT), None);
    assert_eq!(take_aligned_hole(&mut holes, 0, UNIT), None);
    assert_eq!(align_up(u64::MAX - 5, UNIT), None);
}

#[test]
fn carving_never_overlaps_and_keeps_every_byte() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut rnd = |m: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % m
    };
    for _ in 0..300 {
        let mut holes = Vec::new();
        let mut at = rnd(8) * 0x1000;
        for _ in 0..6 {
            at += rnd(8) * 0x1000;
            let len = (1 + rnd(12)) * 0x1000;
            holes.push((at, at + len));
            at += len + 0x1000;
        }
        let total: u64 = holes.iter().map(|(s, e)| e - s).sum();
        let length = (1 + rnd(3)) * UNIT;
        let before = holes.clone();
        match take_aligned_hole(&mut holes, length, UNIT) {
            Some(got) => {
                assert_eq!(got % UNIT, 0);
                assert!(
                    before.iter().any(|&(s, e)| s <= got && got + length <= e),
                    "outside every hole"
                );
                let left: u64 = holes.iter().map(|(s, e)| e - s).sum();
                assert_eq!(left + length, total, "bytes lost or made");
                assert!(holes.windows(2).all(|w| w[0].1 <= w[1].0), "out of order or overlapping");
                assert!(holes.iter().all(|&(s, e)| s < e && (e <= got || s >= got + length)));
            }
            None => assert!(before
                .iter()
                .all(|&(s, e)| align_up(s, UNIT).is_none_or(|a| a + length > e))),
        }
    }
}
