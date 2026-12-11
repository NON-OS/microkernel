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

//! Any words or bytes a guest may send, the ends of i32 and u32 among them,
//! keep the rules at any scale (damage_boxes_check.rs).

use super::{Named, Rng};

/// One of a few words a guest may send: the ends of i32 and u32, zero,
/// small numbers, or any word.
fn edge(r: &mut Rng) -> i32 {
    const EDGES: [i32; 8] = [0, 1, -1, 64, i32::MAX, i32::MIN, i32::MAX - 1, 1 << 30];
    match r.next(3) {
        0 => EDGES[r.next(EDGES.len() as i32) as usize],
        1 => r.next(2000) - 100,
        _ => (r.next(1 << 16) << 16) ^ r.next(1 << 16),
    }
}

#[test]
fn any_words_named_at_any_scale_keep_the_rules() {
    use crate::damage_boxes_check::check;
    for seed in 0..4000u64 {
        let mut r = Rng(seed);
        let named: Vec<Named> = (0..1 + r.next(12))
            .map(|_| (edge(&mut r), edge(&mut r), edge(&mut r), edge(&mut r)))
            .collect();
        let cut = (edge(&mut r) as u32, edge(&mut r) as u32);
        let bound =
            (edge(&mut r) as u32, edge(&mut r) as u32, edge(&mut r) as u32, edge(&mut r) as u32);
        check(&named, r.next(5) as u32, cut, bound);
    }
}

#[test]
fn any_bytes_keep_the_rules() {
    use crate::damage_boxes_check::check_bytes;
    check_bytes(&[]);
    check_bytes(&[0xff; 27]);
    check_bytes(&[0xff; 28 + 16 * 17 + 3]);
    let mut bytes = vec![0u8; 28];
    bytes[0] = 1;
    for (x, y) in [(0i32, 0i32), (500, 0), (0, 500), (500, 500), (20, 0)] {
        for v in [x, y, 10, 10] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    bytes[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
    bytes[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
    check_bytes(&bytes);
}
