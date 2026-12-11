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

//! A file in pieces across packs (version 3), read as a descriptor reads it:
//! each run of the pages of the whole taken from the pieces that hold it, every
//! page checked in its own pack, so the whole comes back at every offset,
//! and a run the pieces do not cover is refused.

use std::collections::BTreeMap;
use std::ops::Range;

use nonos_linux_pack::{build, whole, Kind, Pack, Piece, Source, PAGE};

use super::pages::assemble;
use super::piece_pages::split;

const NAME: &[u8] = b"usr/lib/libLLVM.so.21";

/// 9.5 pages, cut after pages 4 and 7: three pieces.
fn body() -> Vec<u8> {
    (0..PAGE * 19 / 2).map(|i| (i * 13 + i / PAGE) as u8).collect()
}

fn packs(b: &[u8]) -> Vec<Vec<u8>> {
    let cuts = [0, 4 * PAGE, 7 * PAGE, b.len()];
    let mut id = [0u8; 16];
    id.copy_from_slice(&blake3::hash(b).as_bytes()[..16]);
    (0..3)
        .map(|n| {
            let piece =
                Piece { number: n as u16, count: 3, at: cuts[n] as u64, whole: b.len() as u64, id };
            let s = Source {
                name: NAME.to_vec(),
                kind: Kind::File,
                exec: false,
                bytes: &b[cuts[n]..cuts[n + 1]],
                piece: Some(piece),
            };
            build(vec![s]).unwrap()
        })
        .collect()
}

/// The pages of the whole `pages`, fetched from the packs as serving fetches them.
fn fetch(packs: &[Pack<'_>], pages: Range<usize>) -> Result<Vec<Vec<u8>>, &'static str> {
    let entries: Vec<_> = packs.iter().map(|p| p.find(NAME).unwrap()).collect();
    let held: Vec<(usize, usize)> =
        entries.iter().map(|e| (e.piece.unwrap().first_page(), e.pages.len())).collect();
    let mut out = Vec::new();
    for (i, local) in split(&held, pages).ok_or("no such page")? {
        for n in local {
            out.push(packs[i].page(&entries[i], n).map_err(|_| "not its digest")?.to_vec());
        }
    }
    Ok(out)
}

#[test]
fn a_read_of_the_whole_crosses_its_pieces_at_every_offset() {
    let b = body();
    let bytes = packs(&b);
    let parsed: Vec<Pack<'_>> = bytes.iter().map(|p| Pack::parse(p).unwrap()).collect();
    let found: Vec<(Piece, u64)> = parsed
        .iter()
        .map(|p| p.find(NAME).unwrap())
        .map(|e| (e.piece.unwrap(), e.data.len() as u64))
        .collect();
    assert_eq!(whole(&found), Some(vec![0, 1, 2]));
    for (off, len) in [
        (0, u32::MAX),
        (4 * PAGE as u64 - 10, 20),
        (3 * PAGE as u64, 5 * PAGE as u32),
        (9 * PAGE as u64, 100),
    ] {
        let mut got = BTreeMap::new();
        let read =
            assemble(b.len() as u64, off, len, &mut got, |p| fetch(&parsed, p), "cut").unwrap();
        let end = (off as usize).saturating_add(len as usize).min(b.len());
        assert_eq!(read, b[off as usize..end], "{off} {len}");
    }
}

#[test]
fn pages_the_pieces_do_not_cover_are_refused() {
    let pieces = [(0, 4), (4, 3), (7, 3)];
    assert_eq!(split(&pieces, 3..8), Some(vec![(0, 3..4), (1, 0..3), (2, 0..1)]));
    assert_eq!(split(&pieces, 9..10), Some(vec![(2, 2..3)]));
    assert_eq!(split(&pieces, 9..11), None, "past the whole");
    assert_eq!(split(&pieces, 2..2), None, "no page at all");
    assert_eq!(split(&[(0, 4), (5, 3)], 3..6), None, "a gap between pieces");
    assert_eq!(split(&[(0, 4)], 0..4), Some(vec![(0, 0..4)]));
}
