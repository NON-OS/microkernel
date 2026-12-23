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

//! The ends a header names worked out without wrapping: a version 3 header
//! whose names and pages run to the top of the address range is refused as
//! a layout, never wrapped round to an end that fits.

mod common;
#[path = "common/pieces.rs"]
mod pieces_of;

use nonos_linux_pack::{Pack, Refused, ENTRY_LEN, HEADER_LEN};

/// A page digest, 16 bytes: the pages region is a whole number of them.
const DIGEST_LEN: usize = 16;
use pieces_of::{packs, whole};

/// A version 3 pack whose pages end one byte short of the top of the range,
/// `pages` bytes of them, so its piece table would end past it.
fn at_the_top(pages: usize) -> Vec<u8> {
    let (mut b, _) = packs(&whole());
    let count = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let index_end = HEADER_LEN + count * ENTRY_LEN;
    let names = usize::MAX - index_end - pages - 1;
    b[40..48].copy_from_slice(&(names as u64).to_le_bytes());
    b[56..64].copy_from_slice(&(pages as u64).to_le_bytes());
    b
}

#[test]
fn a_piece_table_past_the_top_is_refused() {
    for pages in [DIGEST_LEN, 2 * DIGEST_LEN, 4 * DIGEST_LEN] {
        assert_eq!(Pack::parse(&at_the_top(pages)).err(), Some(Refused::Layout), "pages {pages}");
    }
}

#[test]
fn the_pack_itself_still_reads() {
    let (b, _) = packs(&whole());
    assert!(Pack::parse(&b).is_ok());
}
