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

//! What a page refuses: a changed byte refuses its page alone, reordered or
//! borrowed pages and page numbers out of order are refused, and a byte in
//! the padding refuses the whole pack.

use crate::{big, served, with_big};
use nonos_linux_pack::{build, Pack, Refused, HEADER_LEN, PAGE};

#[test]
fn a_byte_changed_in_one_page_refuses_that_page_alone() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let e = Pack::parse(&bytes).unwrap().find(b"usr/lib/libbig.so").unwrap();
    for page in 0..e.pages.len() {
        for at in [0, 1, PAGE / 2, PAGE - 1] {
            let off = page * PAGE + at;
            if off >= e.data.len() {
                continue;
            }
            let mut bad = bytes.clone();
            bad[e.data.start + off] ^= 0x40;
            let p = Pack::parse(&bad).unwrap();
            let got = served(&p, b"usr/lib/libbig.so");
            for (n, r) in got.iter().enumerate() {
                assert_eq!(r.is_err(), n == page, "byte {off}, page {n}");
            }
            assert_eq!(p.file(&e), Err(Refused::Digest));
            assert!(served(&p, b"usr/lib/libtwin.so").iter().all(Result::is_ok));
        }
    }
}

#[test]
fn reordered_or_borrowed_pages_are_refused() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let p = Pack::parse(&bytes).unwrap();
    let (e, twin) = (p.find(b"usr/lib/libbig.so").unwrap(), p.find(b"usr/lib/libtwin.so").unwrap());
    let page = |e: &nonos_linux_pack::Entry, n: usize| p.page_bytes(e, n).unwrap();
    // Pages 0 and 1 of one file swapped.
    let mut swapped = bytes.clone();
    let (a, c) = (page(&e, 0), page(&e, 1));
    swapped[a.clone()].copy_from_slice(&bytes[c.clone()]);
    swapped[c].copy_from_slice(&bytes[a]);
    let s = Pack::parse(&swapped).unwrap();
    assert_eq!(
        served(&s, b"usr/lib/libbig.so").iter().map(Result::is_ok).collect::<Vec<_>>(),
        [false, false, true, true]
    );
    // A page of another file with other bytes, put in its place.
    let other = p.find(b"usr/share/vimrc").unwrap();
    let mut borrowed = bytes.clone();
    let from = page(&other, 0);
    let to = page(&e, 1);
    let n = from.len().min(to.len());
    borrowed[to.start..to.start + n].copy_from_slice(&bytes[from.start..from.start + n]);
    let s = Pack::parse(&borrowed).unwrap();
    assert!(served(&s, b"usr/lib/libbig.so")[1].is_err());
    // The same bytes at the same place in a twin are that those of twin: a page is
    // bound to its file and number by its slot in the table.
    assert_eq!(served(&p, b"usr/lib/libtwin.so"), served(&p, b"usr/lib/libbig.so"));
    assert_ne!(e.pages, twin.pages);
    assert!(p.verify_page(&e, 0, &bytes[page(&e, 1)]).is_err());
    assert!(p.verify_page(&e, 3, &bytes[page(&e, 3)][..1]).is_err(), "a cut page");
}

#[test]
fn a_byte_in_the_padding_after_a_page_refuses_the_pack_not_a_page() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let e = Pack::parse(&bytes).unwrap().find(b"usr/lib/libbig.so").unwrap();
    let mut bad = bytes.clone();
    bad[e.data.end] = 1;
    assert_eq!(Pack::parse(&bad).err(), Some(Refused::Data));
}

#[test]
fn a_page_number_out_of_order_is_refused() {
    let b = big();
    let bytes = build(with_big(&b)).unwrap();
    let p = Pack::parse(&bytes).unwrap();
    let i = (0..p.len()).find(|&i| p.entry(i).unwrap().name == b"usr/lib/libtwin.so").unwrap();
    for v in [0u64, 1, 1 << 40] {
        let mut bad = bytes.clone();
        let at = HEADER_LEN + i * 48 + 40;
        bad[at..at + 8].copy_from_slice(&v.to_le_bytes());
        assert!(Pack::parse(&bad).is_err(), "first page {v}");
    }
}
