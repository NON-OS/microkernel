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

//! Version 3 piece table held to the format, and pieces found in several
//! packs put together into one whole only when they make one.

mod common;
#[path = "common/pieces.rs"]
mod pieces_of;

use common::vimish;
use nonos_linux_pack::{build, whole as made, Pack, Refused};
use nonos_linux_pack::{PAGE, PIECE_LEN};
use pieces_of::{packs, piece, whole};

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
