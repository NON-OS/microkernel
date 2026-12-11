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
//! A text cut at the special tokens it names outright: each special
//! the text of token, longest first, is found in what is still plain text and
//! becomes that token, as the partition of llama.cpp does.

use alloc::vec::Vec;
use core::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(Range<usize>),
    Token(u32),
}

/// `specials` as (id, text), longest text first.
pub fn partition(text: &str, specials: &[(u32, &str)]) -> Vec<Piece> {
    let mut pieces = alloc::vec![Piece::Text(0..text.len())];
    for (id, needle) in specials.iter().filter(|(_, t)| !t.is_empty()) {
        let mut next = Vec::with_capacity(pieces.len());
        for p in pieces {
            let Piece::Text(r) = p else {
                next.push(p);
                continue;
            };
            let mut at = r.start;
            while let Some(found) = text[at..r.end].find(needle) {
                let start = at + found;
                if start > at {
                    next.push(Piece::Text(at..start));
                }
                next.push(Piece::Token(*id));
                at = start + needle.len();
            }
            if at < r.end {
                next.push(Piece::Text(at..r.end));
            }
        }
        pieces = next;
    }
    pieces
}
