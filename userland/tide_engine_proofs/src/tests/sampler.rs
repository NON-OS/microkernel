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
//! The sampler is the one docs/abi/engine.md specifies.

use tide_engine::sample::{draw, sample, splitmix64, Sampling};

fn seeded(temperature_16: u32, top_k: u32, top_p_16: u32) -> Sampling {
    Sampling { seed: 42, temperature_16, top_k, top_p_16 }
}

#[test]
fn splitmix_is_the_published_generator() {
    // The first outputs of SplitMix64 from state 0, as its reference prints them.
    assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    assert_eq!(splitmix64(0x9E37_79B9_7F4A_7C15), 0x6E78_9E6A_A1B9_65F4);
    let u = draw(7, 3);
    assert_eq!(u, (splitmix64(7 ^ splitmix64(3)) >> 40) as f32 / 16_777_216.0);
    assert!((0.0..1.0).contains(&u));
}

#[test]
fn greedy_takes_the_lowest_of_equal_maxima() {
    let logits = [0.5, 2.0, -1.0, 2.0];
    assert_eq!(sample(&logits, &Sampling::GREEDY, 0), 1);
    assert_eq!(sample(&logits, &seeded(65536, 1, 65536), 9), 1, "top_k 1 is greedy");
}

#[test]
fn a_draw_depends_on_seed_and_position_alone() {
    let logits: Vec<f32> = (0..50).map(|i| (i as f32 * 0.37).sin()).collect();
    let s = seeded(65536, 0, 65536);
    let first: Vec<u32> = (0..200).map(|p| sample(&logits, &s, p)).collect();
    let again: Vec<u32> = (0..200).rev().map(|p| sample(&logits, &s, p)).collect();
    assert!(first.iter().eq(again.iter().rev()), "the order tokens are drawn in changes nothing");
    let distinct: std::collections::BTreeSet<_> = first.iter().collect();
    assert!(distinct.len() > 10, "a flat-ish distribution yields many tokens");
}

#[test]
fn top_p_keeps_the_head_of_the_distribution() {
    // One candidate holds nearly all the weight; a top_p below its share
    // leaves it alone.
    let mut logits = vec![0.0f32; 20];
    logits[7] = 10.0;
    let s = seeded(65536, 0, 32768);
    assert!((0..300).all(|p| sample(&logits, &s, p) == 7));
    let low_t = seeded(64, 0, 65536);
    assert!((0..300).all(|p| sample(&logits, &low_t, p) == 7), "a cold temperature is near greedy");
}
