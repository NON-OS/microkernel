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

//! The context byte layout and the trailer depth and spare-bit rules,
//! pinned in this crate (NKA-2026-159): a constant context, a weakened
//! depth guard and a changed spare-bit sum all passed its tests before.

use super::fixture::PAD_SEED;
use crate::context::{boot_context, capsule_context};
use crate::leaf::pad_leaf;
use crate::params::MAX_DEPTH;
use crate::poseidon::Poseidon;
use crate::trailer::{parse, MAGIC};
use crate::tree::Tree;

#[test]
fn the_contexts_are_measurement_then_big_endian_words() {
    let m: [u8; 32] = core::array::from_fn(|i| i as u8);
    let c = capsule_context(&m, 0x0102_0304_0506_0708, 0x1112_1314_1516_1718);
    assert_eq!(&c[..32], &m);
    assert_eq!(&c[32..40], &[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(&c[40..48], &[0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18]);
    assert_ne!(capsule_context(&m, 1, 2), capsule_context(&m, 2, 1), "caps and epoch differ");
    let b = boot_context(&m, 0x2122_2324_2526_2728);
    assert_eq!(&b[..32], &m);
    assert_eq!(&b[32..40], &[0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28]);
    assert_ne!(boot_context(&[0; 32], 1), boot_context(&[1; 32], 1), "the measurement counts");
}

/// A trailer for slot `index` of a padded tree at `depth`.
fn trailer(depth: usize, index: usize) -> Vec<u8> {
    let h = Poseidon::new();
    let leaves: Vec<_> = (0..1u32 << depth).map(|i| pad_leaf(&h, &PAD_SEED, i)).collect();
    Tree::commit(&h, &leaves, depth).expect("tree").trailer(index).expect("trailer")
}

#[test]
fn a_set_spare_bit_is_refused_at_every_depth_that_has_one() {
    for depth in [3usize, 5, 7] {
        let last = (1usize << depth) - 1;
        let t = trailer(depth, last);
        assert!(parse(&t, depth).is_some(), "depth {depth} as built");
        for bit in depth % 8..8 {
            let mut bad = t.clone();
            *bad.last_mut().expect("dirs") |= 1 << bit;
            assert!(parse(&bad, depth).is_none(), "depth {depth} spare bit {bit}");
        }
    }
    // Depth 8 fills its direction byte: every bit is a direction.
    let t = trailer(8, 255);
    assert_eq!(*t.last().expect("dirs"), 0xFF);
    assert!(parse(&t, 8).is_some());
}

/// A well-formed trailer shape at `depth`, all-zero siblings and directions.
fn shaped(depth: usize) -> Vec<u8> {
    let mut t = MAGIC.to_vec();
    t.push(depth as u8);
    t.resize(9 + depth * 32 + depth.div_ceil(8), 0);
    t
}

#[test]
fn the_depth_guard_admits_one_to_the_maximum() {
    assert!(parse(&shaped(1), 1).is_some());
    assert!(parse(&shaped(MAX_DEPTH), MAX_DEPTH).is_some(), "the maximum itself");
    assert!(parse(&shaped(MAX_DEPTH + 1), MAX_DEPTH + 1).is_none(), "one above");
    assert!(parse(&shaped(0), 0).is_none(), "depth 0");
    assert!(parse(&shaped(4), 5).is_none(), "the depth byte must be the gate's");
}

#[test]
fn a_tree_of_depth_zero_is_refused() {
    let h = Poseidon::new();
    let one = [pad_leaf(&h, &PAD_SEED, 0)];
    assert!(Tree::commit(&h, &one, 0).is_none());
    assert!(Tree::commit(&h, &one, 1).is_none(), "one leaf is not 2^1");
}
