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

//! The word scan of the frame bitmap (bitmap/word_scan.rs) against the scan of
//! one bit at a time it replaces, on every small map and on generated maps
//! across many words, and the search in stretches against the search in one.

use super::alloc_support::{Map, Rng};
use super::bitmap::{find_contiguous_high, scan_high};
use super::bitmap::{Cursor, Scan};

/// The search from the top as the kernel made it before: one bit at a time.
fn bit_scan_high(used: &[bool], count: usize) -> Option<usize> {
    if count == 0 || count > used.len() {
        return None;
    }
    let mut run = 0usize;
    for i in (0..used.len()).rev() {
        run = if used[i] { 0 } else { run + 1 };
        if run >= count {
            return Some(i);
        }
    }
    None
}

fn word_scan(m: &mut Map, count: usize) -> Option<usize> {
    m.s.bits().and_then(|b| find_contiguous_high(&b, count))
}

/// The search in stretches of `words` words, carried on until it ends, and
/// the stretches that answered More.
pub(super) fn in_stretches(m: &mut Map, count: usize, words: usize) -> (Option<usize>, usize) {
    let (mut at, mut more) = (Cursor::start(m.s.frame_count()), 0usize);
    loop {
        let Some(b) = m.s.bits() else { return (None, more) };
        match scan_high(&b, count, at, words) {
            Scan::Found(i) => return (Some(i), more),
            Scan::Done => return (None, more),
            Scan::More(c) => (at, more) = (c, more + 1),
        }
    }
}

/// A map of `len` frames, each in use with chance `per_mille` / 1000, with
/// free runs and used runs drawn long enough to cross words.
pub(super) fn generated(r: &mut Rng, len: usize, per_mille: usize) -> Vec<bool> {
    let mut used = Vec::with_capacity(len);
    while used.len() < len {
        let most = if r.below(4) == 0 { 200 } else { 8 };
        let run = 1 + r.below(most);
        let u = r.below(1000) < per_mille;
        used.extend(std::iter::repeat(u).take(run.min(len - used.len())));
    }
    used
}

#[test]
fn the_word_scan_finds_the_run_the_bit_scan_finds_on_every_small_map() {
    for len in 1..=12usize {
        for pattern in 0u32..(1 << len) {
            let used: Vec<bool> = (0..len).map(|i| pattern >> i & 1 == 1).collect();
            let mut m = Map::of(&used);
            for count in 0..=len + 1 {
                assert_eq!(
                    word_scan(&mut m, count),
                    bit_scan_high(&used, count),
                    "{used:?} {count}"
                );
            }
        }
    }
}

#[test]
fn the_word_scan_finds_the_run_the_bit_scan_finds_on_generated_maps() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    for _ in 0..1500 {
        let len = 1 + r.below(700);
        let density = r.below(1001);
        let used = generated(&mut r, len, density);
        let mut m = Map::of(&used);
        for count in [1, 2, 63, 64, 65, 127, 128, 129, 1 + r.below(len), len, len + 1] {
            assert_eq!(word_scan(&mut m, count), bit_scan_high(&used, count), "len {len} {count}");
        }
    }
}

#[test]
fn a_search_in_stretches_finds_what_one_stretch_finds() {
    let mut r = Rng(0x2545_F491_4F6C_DD1D);
    for _ in 0..800 {
        let len = 1 + r.below(900);
        let density = r.below(1001);
        let used = generated(&mut r, len, density);
        let mut m = Map::of(&used);
        let count = 1 + r.below(len.min(300));
        for words in [1, 2, 3, 7] {
            let (got, _) = in_stretches(&mut m, count, words);
            assert_eq!(got, bit_scan_high(&used, count), "len {len} {count} {words}");
        }
    }
}
