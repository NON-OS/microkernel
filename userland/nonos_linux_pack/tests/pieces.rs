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
#[path = "common/pieces.rs"]
mod pieces_of;

use common::{src, vimish};
use nonos_linux_pack::{build, build_version, Kind, Pack, Piece, Refused, Source};
use nonos_linux_pack::{PAGE, VERSION, VERSION_V3};
use pieces_of::{packs, piece, pieced, whole};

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
