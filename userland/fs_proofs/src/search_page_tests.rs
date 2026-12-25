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

//! The store's search a page at a time (`capsule_vfs`
//! `store/fdtable/search_page.rs`) and the search screen's job over it
//! (`capsule_file_manager` `screen_search/job.rs`): the pages together find
//! what one search finds; each page examines at most PAGE_FILES files and
//! PAGE_BYTES of text, so a search stops between two pages within a few
//! milliseconds; and the screen's hits grow a page at a time.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::files_fixture::{SEARCH_CONTENT, SEARCH_NAMES};
use crate::fm_logic::search_job::{step, Hit, Search, Step, MAX_HITS};
use crate::store::Store;
use crate::vfs_store::search_page::{PAGE_BYTES, PAGE_FILES};

const BOTH: u32 = SEARCH_NAMES | SEARCH_CONTENT;

/// A file of `data` at `path`, its folders implied, owned by one of four
/// owners in turn, as one may name a quarter of what the store keeps.
fn put(s: &mut Store, path: &str, data: &[u8], i: usize) {
    s.install_chunk(path, 0, data, 7 + (i % 4) as u32, true).expect("put");
}

/// A store of `n` files: every seventh named for the needle, every fifth
/// holding it on its third line, every eleventh binary.
fn store(n: usize) -> Store {
    let mut s = Store::new();
    for i in 0..n {
        let name = if i % 7 == 0 {
            alloc::format!("/d/needle{i:05}")
        } else {
            alloc::format!("/d/f{i:05}")
        };
        let body = match (i % 5, i % 11) {
            (_, 0) => b"needle\0binary".to_vec(),
            (0, _) => b"one\ntwo\nthe needle here\n".to_vec(),
            _ => b"nothing\n".to_vec(),
        };
        put(&mut s, &name, &body, i);
    }
    s
}

/// Every page of a search, each held to its bounds: the hits and the pages.
fn pages(s: &Store, max_hits: usize) -> (Vec<(u32, u32, String)>, usize) {
    let (mut all, mut after, mut n) = (Vec::new(), None::<String>, 0);
    loop {
        let (hits, next) = s.search_page("needle", BOTH, max_hits, after.as_deref());
        assert!(hits.len() <= max_hits);
        all.extend(hits.into_iter().map(|(k, l, p)| (k, l, String::from(p))));
        n += 1;
        assert!(n <= 1_000, "the pages did not end");
        let Some(next) = next else { return (all, n) };
        assert!(after.as_deref().is_none_or(|a| next > a), "a page went back");
        after = Some(String::from(next));
    }
}

#[test]
fn the_pages_together_find_what_one_search_finds() {
    let s = store(3_000);
    let one: BTreeSet<(u32, u32, String)> = s
        .search("needle", BOTH, usize::MAX)
        .into_iter()
        .map(|(k, l, p)| (k, l, String::from(p)))
        .collect();
    let (paged, n) = pages(&s, 200);
    let got: BTreeSet<_> = paged.iter().cloned().collect();
    assert_eq!(got.len(), paged.len(), "a hit came twice");
    assert_eq!(got, one);
    assert!(n >= 3_000 / PAGE_FILES, "{n} pages for 3,000 files");
    // Pages cut short by the hits they may carry still miss none.
    let (small, _) = pages(&s, 3);
    assert_eq!(small.into_iter().collect::<BTreeSet<_>>(), one);
}

#[test]
fn a_page_reads_no_more_text_than_its_bound() {
    let mut s = Store::new();
    let big = alloc::vec![b'x'; 1 << 20];
    for i in 0..12 {
        put(&mut s, &alloc::format!("/big/{i:02}"), &big, i);
    }
    let (_, next) = s.search_page("needle", BOTH, 200, None);
    // Four files of 1 MiB reach PAGE_BYTES; the page stops there.
    assert_eq!(PAGE_BYTES, 4 << 20);
    assert_eq!(next, Some("/big/03"));
    let (_, next) = s.search_page("needle", BOTH, 200, Some("/big/03"));
    assert_eq!(next, Some("/big/07"));
}

#[test]
fn a_name_no_reply_carries_is_never_a_hit_nor_a_place_to_go_on() {
    let mut s = Store::new();
    let long = alloc::format!("/d/needle{}", "n".repeat(260));
    put(&mut s, &long, b"needle", 0);
    put(&mut s, "/d/needle-short", b"x", 1);
    let (hits, next) = s.search_page("needle", BOTH, 200, None);
    assert_eq!(hits, alloc::vec![(0, 0, "/d/needle-short")]);
    assert_eq!(next, None);
}

#[test]
fn the_screen_shows_the_hits_a_page_at_a_time_and_keeps_them_when_a_page_fails() {
    let s = store(3_000);
    let page =
        |after: Option<&str>, room: u32| -> Result<(Vec<Hit>, Option<String>), &'static str> {
            let (hits, next) = s.search_page("needle", BOTH, room as usize, after);
            let hits = hits.into_iter().map(|(k, l, p)| (k, l, String::from(p))).collect();
            Ok((hits, next.map(String::from)))
        };
    let (mut search, mut hits, mut seen) = (Search { after: None }, Vec::new(), Vec::new());
    while step(&mut search, &mut hits, "/d/needle00", page) == Step::Going {
        seen.push(hits.len());
    }
    assert!(seen.len() > 2 && seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
    assert!(seen[0] > 0, "the first page showed nothing");
    assert!(hits.len() <= MAX_HITS);
    assert!(hits.iter().all(|h| !h.2.starts_with("/d/needle00")), "a reserved path shown");
    // A page that fails ends the search with what it had found.
    let mut search = Search { after: Some(String::from("/d/f01000")) };
    let failed =
        |_: Option<&str>, _: u32| Err::<(Vec<Hit>, Option<String>), _>("vfs search failed");
    let before = hits.len();
    assert_eq!(step(&mut search, &mut hits, "", failed), Step::Done);
    assert_eq!(hits.len(), before);
}
