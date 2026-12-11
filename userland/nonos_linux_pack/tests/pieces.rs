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

//! Version 3: a file larger than a pack cut into pieces, each its own
//! the file of pack with a record of where it sits in the whole. A pack with no
//! piece is still written as version 2, byte for byte.

mod common;

use common::{src, vimish};
use nonos_linux_pack::{build, build_version, whole as made, Kind, Pack, Piece, Refused, Source};
use nonos_linux_pack::{PAGE, PIECE_LEN, VERSION, VERSION_V3};

/// A whole of 5.5 pages, cut after page 3: two pieces.
fn whole() -> Vec<u8> {
    (0..PAGE * 11 / 2).map(|i| (i / PAGE * 17 + i % 253) as u8).collect()
}

fn piece(number: u16, at: usize, w: &[u8]) -> Piece {
    let mut id = [0u8; 16];
    id.copy_from_slice(&blake3::hash(w).as_bytes()[..16]);
    Piece { number, count: 2, at: at as u64, whole: w.len() as u64, id }
}

fn pieced<'a>(name: &str, bytes: &'a [u8], p: Piece) -> Vec<Source<'a>> {
    let mut s = vimish();
    s.push(Source { piece: Some(p), ..src(name, Kind::File, false, bytes) });
    s
}

fn packs(w: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let cut = 3 * PAGE;
    let a = build(pieced("usr/lib/libhuge.so", &w[..cut], piece(0, 0, w))).unwrap();
    let b = build(pieced("usr/lib/libhuge.so", &w[cut..], piece(1, cut, w))).unwrap();
    (a, b)
}

#[test]
fn a_pack_with_no_piece_is_the_version_2_it_was() {
    assert_eq!(build(vimish()).unwrap(), build_version(vimish(), VERSION).unwrap());
    assert_eq!(&build(vimish()).unwrap()[..8], b"NONOSPK2");
}

#[test]
fn the_pieces_of_two_packs_put_the_whole_back_together() {
    let w = whole();
    let (a, b) = packs(&w);
    let mut back = Vec::new();
    for bytes in [&a, &b] {
        assert_eq!(&bytes[..8], b"NONOSPK3");
        let p = Pack::parse(bytes).unwrap();
        let e = p.find(b"usr/lib/libhuge.so").unwrap();
        let got = e.piece.expect("a piece");
        assert_eq!(got.at as usize, back.len());
        assert_eq!(got.first_page(), back.len() / PAGE);
        for n in 0..e.pages.len() {
            back.extend_from_slice(p.page(&e, n).unwrap());
        }
        assert!(p.find(b"usr/bin/vim").unwrap().piece.is_none());
    }
    assert_eq!(back, w);
}

#[test]
fn a_piece_that_is_not_where_its_record_says_is_not_built() {
    let w = whole();
    let cases = [
        // The first piece starts the file; a later one does not.
        Piece { at: PAGE as u64, ..piece(0, 0, &w) },
        Piece { at: 0, ..piece(1, 0, &w) },
        // Off a page, past the whole, short of its end, or the only piece.
        piece(1, 3 * PAGE + 1, &w),
        Piece { whole: (w.len() + 1) as u64, ..piece(1, 3 * PAGE, &w) },
        Piece { count: 1, ..piece(0, 0, &w) },
        Piece { number: 2, ..piece(1, 3 * PAGE, &w) },
    ];
    for (i, p) in cases.into_iter().enumerate() {
        let bytes = if p.number == 0 { &w[..3 * PAGE] } else { &w[3 * PAGE..] };
        assert_eq!(build(pieced("usr/lib/x", bytes, p)).err(), Some(Refused::Build), "case {i}");
    }
    // A middle piece is whole pages.
    let mid = Piece { count: 3, ..piece(1, 3 * PAGE, &w) };
    assert_eq!(
        build(pieced("usr/lib/x", &w[3 * PAGE..w.len() - 1], mid)).err(),
        Some(Refused::Build)
    );
    // A directory is no piece, and version 2 holds none.
    let mut dir = vimish();
    dir.push(Source { piece: Some(piece(0, 0, &w)), ..src("usr/lib/d", Kind::Dir, false, b"") });
    assert_eq!(build(dir).err(), Some(Refused::Build));
    let two = pieced("usr/lib/x", &w[..3 * PAGE], piece(0, 0, &w));
    assert_eq!(build_version(two, VERSION).err(), Some(Refused::Build));
    assert_eq!(build_version(vimish(), VERSION_V3).err(), Some(Refused::Build));
}

/// The first pack, its piece table offset, and an edit to it parsed.
fn edited(edit: impl FnOnce(&mut Vec<u8>, usize)) -> Result<(), Refused> {
    let (mut a, _) = packs(&whole());
    let table = record_at(&a);
    assert_eq!(a[table + PIECE_LEN..table + 2 * PIECE_LEN], [0; PIECE_LEN]);
    edit(&mut a, table);
    Pack::parse(&a).map(|_| ())
}

fn record_at(a: &[u8]) -> usize {
    let word = |at: usize| u64::from_le_bytes(a[at..at + 8].try_into().unwrap()) as usize;
    // After the names and the page digests: the names of the header offset and
    // length, and its page digests' length.
    word(32) + word(40) + word(56)
}

#[test]
fn a_piece_table_held_to_the_format() {
    assert_eq!(edited(|_, _| {}), Ok(()));
    // Version 3 with no pieces, and version 2 counting one.
    assert_eq!(edited(|a, _| a[10] = 0), Err(Refused::Magic));
    let mut two = build(vimish()).unwrap();
    two[10] = 1;
    assert_eq!(Pack::parse(&two).err(), Some(Refused::Magic));
    // A record naming no entry, or with its reserved bytes set.
    assert_eq!(
        edited(|a, t| a[t..t + 4].copy_from_slice(&99u32.to_le_bytes())),
        Err(Refused::Layout)
    );
    assert_eq!(edited(|a, t| a[t + 47] = 1), Err(Refused::Layout));
    // A record naming a link, or a first piece that is the whole.
    assert_eq!(edited(|a, t| a[t..t + 4].copy_from_slice(&0u32.to_le_bytes())), Err(Refused::Data));
    let short = (3 * PAGE as u64).to_le_bytes();
    assert_eq!(edited(|a, t| a[t + 16..t + 24].copy_from_slice(&short)), Err(Refused::Data));
}

#[test]
fn pieces_make_one_whole_only_when_every_one_is_there_once_and_in_place() {
    let w = whole();
    let cut = 3 * PAGE;
    let (a, b) = ((piece(0, 0, &w), cut as u64), (piece(1, cut, &w), (w.len() - cut) as u64));
    assert_eq!(made(&[a, b]), Some(vec![0, 1]));
    assert_eq!(made(&[b, a]), Some(vec![1, 0]));
    // One missing, one twice, one of another whole, or one out of place.
    assert_eq!(made(&[a]), None);
    assert_eq!(made(&[a, a]), None);
    assert_eq!(made(&[]), None);
    let mut other = b;
    other.0.id[0] ^= 1;
    assert_eq!(made(&[a, other]), None);
    let short = (a.0, a.1 - PAGE as u64);
    assert_eq!(made(&[short, b]), None);
}
