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
//! DeepSeek `deepseek-llm` pre-tokenizer: six patterns in turn, each
//! cutting every piece the ones before left into its matches and the text
//! between them, as llama.cpp runs them with C++'s regex engine:
//! `[\r\n]`, `\s?[letters]+`, `\s?[punctuation]+`, `\s+$` (the end of
//! a piece), `[CJK]+`, `\p{N}+`. The letter, punctuation and CJK classes
//! are the patterns' own ranges; `\s` is C++'s, the six ASCII spaces, to
//! which llama.cpp turns every other space before matching, so that a
//! non-ASCII space is a space and nothing else.

use crate::unicode::{is_number, is_space};
use alloc::vec::Vec;
use core::ops::Range;

#[rustfmt::skip]
const LETTERS: &[(u32, u32)] = &[
    (0x41, 0x5A), (0x61, 0x7A), (0xB5, 0xB5), (0xC0, 0xD6), (0xD8, 0xF6), (0xF8, 0x1BA),
    (0x1BC, 0x1BF), (0x1C4, 0x293), (0x295, 0x2AF), (0x370, 0x373), (0x376, 0x376), (0x377, 0x377),
    (0x37B, 0x37D), (0x37F, 0x37F), (0x386, 0x386), (0x388, 0x38A), (0x38C, 0x38C), (0x38E, 0x3A1),
    (0x3A3, 0x3F5), (0x3F7, 0x481), (0x48A, 0x52F), (0x531, 0x556), (0x10A0, 0x10C5), (0x13A0, 0x13F5),
    (0x13F8, 0x13FD), (0x1C90, 0x1CBA), (0x1CBD, 0x1CBF), (0x1D00, 0x1D2B), (0x1D6B, 0x1D77), (0x1D79, 0x1D9A),
    (0x1E00, 0x1F15), (0x1F18, 0x1F1D), (0x1F20, 0x1F45), (0x1F48, 0x1F4D), (0x1F50, 0x1F57), (0x1F59, 0x1F59),
    (0x1F5B, 0x1F5B), (0x1F5D, 0x1F5D), (0x1F5F, 0x1F7D), (0x1F80, 0x1FB4), (0x1FB6, 0x1FBC), (0x1FBE, 0x1FBE),
    (0x1FC2, 0x1FC4), (0x1FC6, 0x1FCC), (0x1FD0, 0x1FD3), (0x1FD6, 0x1FDB), (0x1FE0, 0x1FEC), (0x1FF2, 0x1FF4),
    (0x1FF6, 0x1FFC), (0x2102, 0x2102), (0x2107, 0x2107), (0x210A, 0x2113), (0x2115, 0x2115), (0x2119, 0x211D),
    (0x2124, 0x2124), (0x2126, 0x2126), (0x2128, 0x2128), (0x212A, 0x212D), (0x212F, 0x2134), (0x2139, 0x2139),
    (0x213C, 0x213F), (0x2145, 0x2149), (0x214E, 0x214E), (0x2183, 0x2183), (0x2184, 0x2184), (0x2C00, 0x2C7B),
    (0x2C7E, 0x2CE4), (0x2CEB, 0x2CEE), (0x2CF2, 0x2CF2), (0x2CF3, 0x2CF3), (0xA640, 0xA66D), (0xA680, 0xA69B),
    (0xA722, 0xA76F), (0xA771, 0xA787), (0xA78B, 0xA78E), (0xAB70, 0xABBF), (0xFB00, 0xFB06), (0xFB13, 0xFB17),
    (0xFF21, 0xFF3A), (0xFF41, 0xFF5A), (0x10400, 0x1044F), (0x104B0, 0x104D3), (0x104D8, 0x104FB), (0x10C80, 0x10CB2),
    (0x10CC0, 0x10CF2), (0x118A0, 0x118DF), (0x1E900, 0x1E943),
];

#[rustfmt::skip]
const PUNCTUATION: &[(u32, u32)] = &[
    (0x21, 0x2F), (0x3A, 0x7E), (0xFF01, 0xFF0F), (0xFF1A, 0xFF5E), (0x2018, 0x201F), (0x3000, 0x3002),
];

#[rustfmt::skip]
const CJK: &[(u32, u32)] = &[
    (0x4E00, 0x9FA5), (0x800, 0x4E00), (0xAC00, 0xD7FF),
];

fn space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r') || (!c.is_ascii() && is_space(c))
}

fn within(table: &[(u32, u32)], c: char) -> bool {
    !space(c) && table.iter().any(|(a, b)| (*a..=*b).contains(&(c as u32)))
}

/// `\p{N}` as llama.cpp collapses it: an ASCII digit, or a number that is
/// neither ASCII nor whitespace.
fn number(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && !is_space(c) && is_number(c))
}

/// A run of `class` from `p`, with one ASCII space before it when `spaced`.
fn run(
    cs: &[char],
    p: usize,
    end: usize,
    spaced: bool,
    class: &dyn Fn(char) -> bool,
) -> Option<usize> {
    let from = if spaced && space(cs[p]) && p + 1 < end && class(cs[p + 1]) { p + 1 } else { p };
    let mut q = from;
    while q < end && class(cs[q]) {
        q += 1;
    }
    (q > from).then_some(q)
}

/// The end of the match of pattern `rule` starting at `p`, if one does.
fn at(rule: usize, cs: &[char], p: usize, end: usize) -> Option<usize> {
    match rule {
        0 => matches!(cs[p], '\r' | '\n').then_some(p + 1),
        1 => run(cs, p, end, true, &|c| within(LETTERS, c)),
        2 => run(cs, p, end, true, &|c| within(PUNCTUATION, c)),
        3 => cs[p..end].iter().all(|c| space(*c)).then_some(end),
        4 => run(cs, p, end, false, &|c| within(CJK, c)),
        _ => run(cs, p, end, false, &number),
    }
}

/// The pieces of `cs`, as ranges of characters, in order.
pub fn pieces(cs: &[char]) -> Vec<Range<usize>> {
    let mut pieces = alloc::vec![0..cs.len()];
    for rule in 0..6 {
        let mut next = Vec::with_capacity(pieces.len());
        for r in pieces {
            let (mut p, mut gap) = (r.start, r.start);
            while p < r.end {
                match at(rule, cs, p, r.end) {
                    Some(q) => {
                        if gap < p {
                            next.push(gap..p);
                        }
                        next.push(p..q);
                        (p, gap) = (q, q);
                    }
                    None => p += 1,
                }
            }
            if gap < r.end {
                next.push(gap..r.end);
            }
        }
        pieces = next;
    }
    pieces
}
