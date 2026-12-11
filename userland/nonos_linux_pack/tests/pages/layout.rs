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

//! Where pages sit: a file of a page or more starts on one and its pages
//! rebuild it, their digests are in the head, and a range maps to its pages.

use crate::{big, served, with_big};
use nonos_linux_pack::{build, Index, Kind, Pack, HEADER_LEN, PAGE};

#[test]
fn a_file_of_a_page_or_more_starts_on_a_page_and_its_pages_rebuild_it() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let p = Pack::parse(&bytes).unwrap();
    assert!(p.paged());
    for i in 0..p.len() {
        let e = p.entry(i).unwrap();
        if e.kind == Kind::File && !e.data.is_empty() {
            let align = if e.data.len() >= PAGE { PAGE } else { 64 };
            assert_eq!(e.data.start % align, 0, "{:?}", e.name);
            assert_eq!(e.pages.len(), e.data.len().div_ceil(PAGE));
            let whole: Vec<u8> = served(&p, e.name).into_iter().flat_map(|r| r.unwrap()).collect();
            assert_eq!(whole, p.file(&e).unwrap());
        }
    }
    assert_eq!(p.find(b"usr/lib/libbig.so").unwrap().pages.len(), 4);
    assert!(p.find(b"usr/share/vim").unwrap().pages.is_empty());
    assert!(p.find(b"usr/bin/vi").unwrap().pages.is_empty());
}

#[test]
fn the_page_digests_are_in_the_head() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let head = Index::data_start(&bytes[..HEADER_LEN], bytes.len()).unwrap();
    let table = u64::from_le_bytes(bytes[56..64].try_into().unwrap()) as usize;
    let p = Index::parse(&bytes[..head], bytes.len()).unwrap();
    let pages: usize = (0..p.len()).map(|i| p.entry(i).unwrap().pages.len()).sum();
    assert_eq!(table, pages * 16);
    // A changed digest is a changed head, which the trailer over it refuses;
    // read without that check, it refuses its page.
    let mut bad = bytes.clone();
    let e = Pack::parse(&bytes).unwrap().find(b"usr/lib/libbig.so").unwrap();
    let names_end = {
        let p = Pack::parse(&bytes).unwrap();
        (0..p.len())
            .map(|i| p.entry(i).unwrap())
            .map(|e| e.name.as_ptr() as usize - bytes.as_ptr() as usize + e.name.len())
            .max()
            .unwrap()
    };
    let slot = names_end + (e.pages.start + 2) * 16;
    assert!(slot + 16 <= head);
    bad[slot] ^= 1;
    let p = Pack::parse(&bad).unwrap();
    let pages = served(&p, b"usr/lib/libbig.so");
    assert_eq!(pages.iter().map(Result::is_ok).collect::<Vec<_>>(), [true, true, false, true]);
}

#[test]
fn pages_over_a_range_cut_at_the_files_end() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let p = Pack::parse(&bytes).unwrap();
    let e = p.find(b"usr/lib/libbig.so").unwrap();
    assert_eq!(p.pages_over(&e, 0, 832), 0..1);
    assert_eq!(p.pages_over(&e, PAGE - 1, 2), 0..2);
    assert_eq!(p.pages_over(&e, PAGE, PAGE), 1..2);
    assert_eq!(p.pages_over(&e, 0, usize::MAX), 0..4);
    assert_eq!(p.pages_over(&e, e.data.len(), 1), 0..0);
    assert_eq!(p.pages_over(&e, 5, 0), 0..0);
}
