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

//! The bitmap reads beside the word scan, on the view that now keeps the free
//! count: a stretch reads its words and no more, the run checks a word at a
//! time answer as the bits do, and the scans the allocator keeps (lowest
//! run, first free, longest run) answer as their rules on generated maps.

use super::alloc_support::{Map, Rng};
use super::bitmap::largest_free_run;
use super::bitmap::{find_contiguous_free, find_first_free, is_range_allocated, top_used};
use super::phys_word_scan_tests::{generated, in_stretches};

#[test]
fn a_stretch_reads_its_words_and_no_more() {
    for len in [1usize, 63, 64, 65, 640, 641, 4096, 10_000] {
        let mut m = Map::of(&vec![true; len]);
        for words in [1usize, 2, 5, 64] {
            let (got, more) = in_stretches(&mut m, 1, words);
            assert_eq!(got, None);
            assert_eq!(more, len.div_ceil(64).div_ceil(words) - 1, "len {len} words {words}");
        }
    }
}

#[test]
fn the_run_checks_a_word_at_a_time_answer_as_the_bits_do() {
    let mut r = Rng(0xD1B5_4A32_D192_ED03);
    for _ in 0..3000 {
        let len = 1 + r.below(400);
        let density = r.below(1001);
        let used = generated(&mut r, len, density);
        let mut m = Map::of(&used);
        let (start, count) = (r.below(len + 2), r.below(len + 2));
        let inside = start + count <= len;
        let all = inside.then(|| used[start..start + count].iter().all(|&x| x));
        let top = (start..start + count).rev().find(|&i| inside && used[i]);
        let b = m.s.bits();
        let got =
            b.as_ref().map(|b| (is_range_allocated(b, start, count), top_used(b, start, count)));
        assert_eq!(got, Some((all, top)), "{start} {count}");
    }
}

#[test]
fn the_scans_the_allocator_keeps_answer_as_their_rules() {
    let mut r = Rng(0x94D0_49BB_1331_11EB);
    for _ in 0..1500 {
        let len = 1 + r.below(300);
        let density = r.below(1001);
        let used = generated(&mut r, len, density);
        let mut m = Map::of(&used);
        let (count, from) = (1 + r.below(len), r.below(2 * len));
        let low = (0..=len - count).find(|&i| used[i..i + count].iter().all(|&u| !u));
        let first = (0..len).map(|k| (from % len + k) % len).find(|&i| !used[i]);
        let longest = used.split(|&u| u).map(<[bool]>::len).max().unwrap_or(0);
        let b = m.s.bits();
        let got = b.as_ref().map(|b| (find_contiguous_free(b, count), find_first_free(b, from)));
        assert_eq!(got, Some((low, first)), "len {len} {count} {from}");
        assert_eq!(b.as_ref().map(largest_free_run), Some(longest));
    }
}
