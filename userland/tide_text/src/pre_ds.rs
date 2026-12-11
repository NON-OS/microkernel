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

use crate::pre_ds_classes::{CJK, LETTERS, PUNCTUATION};
use crate::unicode::{is_number, is_space};
use alloc::vec::Vec;
use core::ops::Range;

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
    cascade(cs, 6, &at)
}

/// The end of the match of rule `rule` starting at `p` in `cs`, within a
/// piece ending at `end`.
pub(crate) type Rule = dyn Fn(usize, &[char], usize, usize) -> Option<usize>;

/// Patterns `0..rules` in turn, `at(rule, cs, p, end)` the end of the
/// match of a rule starting at `p` within a piece ending at `end`: each
/// cuts every piece into its matches and the text between them.
pub(crate) fn cascade(cs: &[char], rules: usize, at: &Rule) -> Vec<Range<usize>> {
    let mut pieces = alloc::vec![0..cs.len()];
    for rule in 0..rules {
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
