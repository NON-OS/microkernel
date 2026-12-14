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

//! The read of a MkMprotect range (protect_leaves.rs Room, protect_view.rs):
//! it stops at the first page absent or held, and the answer is the one a
//! read of the whole range gives, for every range of up to four pages; the
//! memory is taken once and no read takes more, a page past it refusing
//! the call; the frames a surface holds are marked in that memory.

use super::super::consts::{PROT_EXEC, PROT_READ, PROT_WRITE};
use super::super::protect_chunks::CHUNK_PAGES;
use super::super::protect_leaves::{Room, EXEC, FRAME, HELD, PRESENT};
use super::super::protect_rule::{first_refusal, PageNow, Refusal};

const VIEW: &str = include_str!("../../../../src/syscall/microkernel/memory/protect_view.rs");
const C: u64 = CHUNK_PAGES;

/// A page as View::page reads its word, no RELRO, `held` for its frame.
fn of_word(leaf: u64, held: bool) -> Option<PageNow> {
    let exec = leaf & EXEC != 0;
    if leaf & HELD != 0 {
        return Some(PageNow { exec, held: true, relro: false });
    }
    (leaf & PRESENT != 0).then_some(PageNow { exec, held, relro: false })
}

fn page(room: &Room, i: usize) -> Option<PageNow> {
    let leaf = room.leaves().get(i).copied().unwrap_or(0);
    of_word(leaf, room.held(leaf & FRAME))
}

fn read(room: &mut Room, pages: u64, leaf: impl Fn(usize) -> u64) -> &Room {
    room.read(pages, leaf);
    room
}

#[test]
fn an_unmapped_range_reads_one_word_and_refuses() {
    let mut room = Room::new(C).expect("memory");
    let asked = std::cell::Cell::new(0);
    let room = read(&mut room, C, |_| {
        asked.set(asked.get() + 1);
        0
    });
    assert_eq!((asked.get(), room.leaves().len()), (1, 1));
    let pages = (0..C as usize).map(|i| page(room, i));
    assert_eq!(first_refusal(pages, PROT_READ), Some(Refusal::NoMem));
}

#[test]
fn the_read_stops_at_the_first_page_absent_or_held() {
    let mut room = Room::new(C).expect("memory");
    for (k, stop) in [(0, 0), (5, HELD), (7, HELD | PRESENT | 0x5000), (9, 0)] {
        let leaf = |i: usize| if i == k { stop } else { PRESENT | (i as u64 + 1) << 12 };
        assert_eq!(read(&mut room, C, leaf).leaves().len(), k + 1, "stop at {k}");
    }
    let whole = read(&mut room, 6, |i| PRESENT | (i as u64 + 1) << 12);
    assert_eq!(whole.leaves().len(), 6, "a range mapped end to end is read whole");
}

#[test]
fn no_read_takes_memory_and_a_page_past_the_room_refuses() {
    let mut room = Room::new(4).expect("memory");
    let (at, cap) = (room.leaves().as_ptr(), 4);
    for pages in [1, 4, 6, C] {
        let room = read(&mut room, pages, |i| PRESENT | (i as u64 + 1) << 12);
        assert_eq!(room.leaves().len() as u64, pages.min(cap), "{pages} pages");
        assert!(room.leaves().as_ptr() == at, "{pages} pages: the room is not moved");
        let all = (0..pages as usize).map(|i| page(room, i));
        let want = (pages > cap).then_some(Refusal::NoMem);
        assert_eq!(first_refusal(all, PROT_READ), want, "{pages} pages");
    }
}

#[test]
fn a_frame_a_surface_holds_is_marked_on_every_page_that_maps_it() {
    let mut room = Room::new(8).expect("memory");
    let words = [0x7000, 0x3000, 0x7000, 0x1000].map(|f| PRESENT | f);
    read(&mut room, 4, |i| words[i]);
    room.mark(0x7123);
    room.mark(0x9000);
    let held: Vec<bool> = (0..4).map(|i| page(&room, i).expect("present").held).collect();
    assert_eq!(held, [true, false, true, false]);
    assert!(!room.held(0x9000), "a frame not read is never marked");
    read(&mut room, 4, |i| words[i]);
    assert!(!room.held(0x7000), "a new read starts unmarked");
    assert!(VIEW.contains("held_among(|frame| self.room.mark(frame));"));
    assert!(!VIEW.contains("Vec"), "the view takes memory only in Room::new");
}

/// absent, a block, the clock page that runs, present, present and running.
const KINDS: [u64; 5] = [0, HELD, PRESENT | HELD | EXEC, PRESENT, PRESENT | EXEC];

#[test]
fn the_answer_is_the_one_a_whole_read_gives() {
    let prots = [0, PROT_READ, PROT_READ | PROT_WRITE, PROT_READ | PROT_EXEC, PROT_EXEC];
    let mut room = Room::new(4).expect("memory");
    for pattern in 0..KINDS.len().pow(4) {
        let words: Vec<u64> =
            (0..4).map(|i| KINDS[pattern / KINDS.len().pow(i) % KINDS.len()]).collect();
        read(&mut room, 4, |i| words[i] | (i as u64 + 1) << 12);
        for prot in prots {
            let whole = first_refusal(words.iter().map(|w| of_word(*w, false)), prot);
            let cut = first_refusal((0..4).map(|i| page(&room, i)), prot);
            assert_eq!(whole, cut, "{words:?} prot {prot}");
        }
    }
}
