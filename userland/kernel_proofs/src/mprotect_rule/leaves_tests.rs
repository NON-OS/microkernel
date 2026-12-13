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

//! The read of a MkMprotect range (protect_leaves.rs, protect_view.rs):
//! it stops at the first page absent or held, takes memory by the pages
//! read, not by the length asked, and the answer is the one a read of the
//! whole range gives, for every range of up to four pages.

use super::super::consts::{PROT_EXEC, PROT_READ, PROT_WRITE};
use super::super::protect_leaves::{present_frames, read_leaves, EXEC, FRAME, HELD, PRESENT};
use super::super::protect_rule::{first_refusal, PageNow, Refusal};

const VIEW: &str = include_str!("../../../../src/syscall/microkernel/memory/protect_view.rs");

/// The pages of the 2560 MiB bound of MkMmap.
const BOUND: u64 = 2560 << 8;

/// A page as View::page reads its word, no surface or RELRO.
fn page(leaves: &[u64], i: usize) -> Option<PageNow> {
    let leaf = leaves.get(i).copied().unwrap_or(0);
    if leaf & HELD != 0 {
        return Some(PageNow { exec: leaf & EXEC != 0, held: true, relro: false });
    }
    (leaf & PRESENT != 0).then_some(PageNow { exec: leaf & EXEC != 0, held: false, relro: false })
}

#[test]
fn an_unmapped_range_takes_one_word() {
    let mut asked = 0;
    let leaves = read_leaves(BOUND, |_| {
        asked += 1;
        0
    })
    .expect("memory");
    assert_eq!((asked, leaves.len()), (1, 1));
    assert!(leaves.capacity() < 16, "{} words reserved", leaves.capacity());
    assert_eq!(
        first_refusal((0..BOUND as usize).map(|i| page(&leaves, i)), PROT_READ),
        Some(Refusal::NoMem)
    );
}

#[test]
fn the_read_stops_at_the_first_page_absent_or_held() {
    for (k, stop) in [(0, 0), (5, HELD), (7, HELD | PRESENT | 0x5000), (9, 0)] {
        let leaves = read_leaves(BOUND, |i| if i == k { stop } else { PRESENT | (i as u64) << 12 });
        assert_eq!(leaves.expect("memory").len(), k + 1, "stop at {k}");
    }
    let whole = read_leaves(6, |i| PRESENT | (i as u64 + 1) << 12).expect("memory");
    assert_eq!(whole.len(), 6, "a range mapped end to end is read whole");
}

#[test]
fn the_frames_are_those_of_the_present_pages_only() {
    let leaves = [PRESENT | 0x3000, PRESENT | HELD | 0x9000, PRESENT | EXEC | 0x1000];
    assert_eq!(leaves.map(|l| l & FRAME), [0x3000, 0x9000, 0x1000]);
    let frames = present_frames(&leaves).expect("memory");
    assert_eq!((frames.as_slice(), frames.capacity()), (&[0x1000, 0x3000][..], 2));
    assert!(!VIEW.contains("try_reserve_exact(pages"), "nothing reserved by the length asked");
    assert!(VIEW.contains("held_among(&present_frames(&leaves)?)?"));
}

/// absent, a block, the clock page that runs, present, present and running.
const KINDS: [u64; 5] = [0, HELD, PRESENT | HELD | EXEC, PRESENT, PRESENT | EXEC];

#[test]
fn the_answer_is_the_one_a_whole_read_gives() {
    let prots = [0, PROT_READ, PROT_READ | PROT_WRITE, PROT_READ | PROT_EXEC, PROT_EXEC];
    for pattern in 0..KINDS.len().pow(4) {
        let words: Vec<u64> =
            (0..4).map(|i| KINDS[pattern / KINDS.len().pow(i) % KINDS.len()]).collect();
        let read = read_leaves(4, |i| words[i] | (i as u64 + 1) << 12).expect("memory");
        for prot in prots {
            let whole = first_refusal((0..4).map(|i| page(&words, i)), prot);
            let cut = first_refusal((0..4).map(|i| page(&read, i)), prot);
            assert_eq!(whole, cut, "{words:?} prot {prot}");
        }
    }
}
