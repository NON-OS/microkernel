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

//! MkMprotect in chunks (protect_chunks.rs), run on a model range: the
//! chunks cover the range exactly and none is longer than CHUNK_PAGES, so
//! a view is bounded whatever the length; a refusal anywhere answers as a
//! read of the whole range does and changes nothing; and every page that
//! changes was judged on the read its change uses.

use super::super::consts::{MAX_MMAP_SIZE, PAGE_SIZE, PROT_READ};
use super::super::protect_chunks::{chunks, judge_then_change, CHUNK_PAGES};
use super::super::protect_rule::{first_refusal, PageNow, Refusal};

const C: u64 = CHUNK_PAGES;
const OK: Option<PageNow> = Some(PageNow { exec: false, held: false, relro: false });
const HELD: Option<PageNow> = Some(PageNow { exec: false, held: true, relro: false });

fn errno(r: Refusal) -> i64 {
    match r {
        Refusal::Inval => -22,
        Refusal::NoMem => -12,
        Refusal::Acces => -13,
    }
}

/// The call on `pages`, `after_first` run between the two passes; the
/// answer, the pages changed in order, and the longest read.
fn call(
    pages: &mut Vec<Option<PageNow>>,
    after_first: impl Fn(&mut Vec<Option<PageNow>>),
) -> (Result<(), i64>, Vec<u64>, u64) {
    let n = pages.len() as u64;
    let state = std::cell::RefCell::new((std::mem::take(pages), Vec::new(), 0u64, 0u64));
    let mut view = (0, Vec::with_capacity(C as usize));
    let out = judge_then_change(
        n,
        &mut view,
        |(at, view), first, count| {
            let mut s = state.borrow_mut();
            if s.3 == n.div_ceil(C) {
                after_first(&mut s.0);
            }
            s.3 += 1;
            s.2 = s.2.max(count);
            view.clear();
            view.extend_from_slice(&s.0[first as usize..(first + count) as usize]);
            *at = first;
        },
        |(_, view), count| {
            assert_eq!(view.len() as u64, count);
            first_refusal(view.iter().copied(), PROT_READ).map_or(Ok(()), |r| Err(errno(r)))
        },
        |first, count, (at, view)| {
            assert!(*at == first && view.iter().all(|p| *p == OK), "changed as judged");
            state.borrow_mut().1.extend(first..first + count);
            Ok(())
        },
    );
    assert_eq!(view.1.capacity(), C as usize, "every read in the room of one chunk");
    let (back, changed, longest, _) = state.into_inner();
    *pages = back;
    (out, changed, longest)
}

#[test]
fn the_chunks_cover_the_range_exactly_and_are_bounded() {
    let max = (MAX_MMAP_SIZE / PAGE_SIZE) as u64;
    for pages in [0, 1, C - 1, C, C + 1, 3 * C + 5, max] {
        let mut next = 0;
        for (first, count) in chunks(pages) {
            assert!(first == next && count > 0 && count <= C, "{pages}: {first} {count}");
            next = first + count;
        }
        assert_eq!(next, pages, "{pages}");
    }
}

#[test]
fn a_refusal_anywhere_answers_as_the_whole_range_and_changes_nothing() {
    let n = 2 * C + 3;
    for (bad, what) in [(0, HELD), (C - 1, None), (C, HELD), (2 * C + 2, None), (2 * C + 2, HELD)] {
        let mut pages = vec![OK; n as usize];
        pages[bad as usize] = what;
        let whole = first_refusal(pages.iter().copied(), PROT_READ).map(errno);
        let (out, changed, longest) = call(&mut pages, |_| {});
        assert_eq!(out, Err(whole.unwrap_or(0)), "page {bad}");
        assert!(changed.is_empty() && longest <= C, "page {bad}: {} changed", changed.len());
    }
}

#[test]
fn the_first_refusal_in_address_order_is_the_answer() {
    let mut pages = vec![OK; (3 * C) as usize];
    (pages[(C + 7) as usize], pages[(2 * C) as usize]) = (HELD, None);
    assert_eq!(call(&mut pages, |_| {}).0, Err(-13));
}

#[test]
fn every_page_changes_once_on_the_read_it_was_judged_on() {
    let mut pages = vec![OK; (3 * C + 5) as usize];
    let (out, changed, longest) = call(&mut pages, |_| {});
    assert_eq!(out, Ok(()));
    assert_eq!(changed, (0..3 * C + 5).collect::<Vec<_>>());
    assert!(longest <= C);
    // A page that is not what the first pass found refuses its chunk on the
    // second read: the chunks before it changed, judged; none after.
    let (out, changed, _) = call(&mut pages, |p| p[(C + 9) as usize] = HELD);
    assert_eq!((out, changed), (Err(-13), (0..C).collect::<Vec<_>>()));
}
