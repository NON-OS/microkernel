// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The seed exists once: whatever it passed through is zero afterwards.

use core::mem::{ManuallyDrop, MaybeUninit};

use zeroize::Zeroize;

use crate::entropy::seed::Seed;
use crate::entropy::squeeze::squeeze;
use crate::entropy::types::{DS_ENTROPY_ACCUM, DS_ENTROPY_OUTPUT};

fn collection() -> [u8; 64] {
    core::array::from_fn(|i| i as u8 + 1)
}

#[test]
fn taking_a_seed_leaves_the_collection_zero() {
    let mut collected = collection();
    let mut seed = Seed::empty();
    seed.take(&mut collected);
    assert_eq!(collected, [0; 64]);
    assert!(!seed.is_empty());
}

#[test]
fn handing_a_seed_over_leaves_one_copy() {
    let mut seed = Seed::empty();
    seed.take(&mut collection());
    let mut handoff = [0u8; 32];
    seed.hand_over(&mut handoff);
    assert_eq!(handoff[..], collection()[..32]);
    assert!(seed.is_empty());
}

#[test]
fn a_dropped_seed_is_zero() {
    let mut place = MaybeUninit::new(ManuallyDrop::new(Seed::empty()));
    // SAFETY: the place holds a Seed; after the drop its bytes are read as
    // plain bytes, which they are, and never as a Seed again.
    unsafe {
        let seed = &mut *place.as_mut_ptr();
        seed.take(&mut collection());
        ManuallyDrop::drop(seed);
        assert_eq!(place.as_ptr().cast::<[u8; 32]>().read_volatile(), [0; 32]);
    }
}

#[test]
fn the_output_is_drawn_under_its_own_domain() {
    let mut acc = blake3::Hasher::new_derive_key(DS_ENTROPY_ACCUM);
    acc.update(b"sources");
    let root = acc.finalize();
    let mut out = [0u8; 64];
    squeeze(&mut acc, &mut out);
    let mut expected = [0u8; 64];
    blake3::Hasher::new_derive_key(DS_ENTROPY_OUTPUT)
        .update(root.as_bytes())
        .finalize_xof()
        .fill(&mut expected);
    assert_eq!(out, expected);
}

#[test]
fn the_accumulator_is_zero_after_the_draw() {
    let mut acc = blake3::Hasher::new_derive_key(DS_ENTROPY_ACCUM);
    acc.update(b"sources");
    squeeze(&mut acc, &mut [0u8; 64]);
    let mut zero = blake3::Hasher::new_derive_key(DS_ENTROPY_ACCUM);
    zero.zeroize();
    assert_eq!(acc.finalize(), zero.finalize());
}
