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
//! The `kimi-k2` pre-tokenizer of Kimi K2, as llama.cpp runs it by a
//! handler of its own rather than a pattern: from each char in turn, a run
//! of Han; a word of letters other than Han, after at most one char that
//! is no line break, letter or number, with an optional contraction after
//! it; numbers three at a time; other chars that are no space, letter or
//! number, after at most one space, then line breaks; spaces through the
//! last line break; spaces but the last when more follow; spaces; else
//! the char alone. Marks are not letters here, unlike in its pattern.

use crate::unicode::{is_letter, is_number, is_space};
use alloc::vec::Vec;
use core::ops::Range;

fn han(c: char) -> bool {
    matches!(
        c as u32,
        0x4E00..=0x9FFF
            | 0x3400..=0x4DBF
            | 0x20000..=0x2A6DF
            | 0x2A700..=0x2EBEF
            | 0xF900..=0xFAFF
            | 0x2F800..=0x2FA1F
    )
}

fn line(c: char) -> bool {
    matches!(c, '\r' | '\n')
}

/// The end of the word or run that starts at `p`, within `cs`.
fn next(cs: &[char], p: usize) -> usize {
    let get = |q: usize| cs.get(q).copied();
    let is = |q: usize, f: &dyn Fn(char) -> bool| get(q).is_some_and(f);
    let run = |mut q: usize, f: &dyn Fn(char) -> bool| {
        while is(q, f) {
            q += 1;
        }
        q
    };
    let word = |c: char| is_letter(c) && !han(c);
    let c = cs[p];
    if han(c) {
        return run(p, &han);
    }
    let lead = !(line(c) || is_letter(c) || is_number(c));
    if word(c) || (lead && is(p + 1, &word)) {
        let q = run(p + usize::from(lead), &word);
        let lower = |q: usize| get(q).map(|c| c.to_ascii_lowercase());
        return match (get(q), lower(q + 1), lower(q + 2)) {
            (Some('\''), Some('s' | 't' | 'm' | 'd'), _) => q + 2,
            (Some('\''), Some('r' | 'v'), Some('e')) | (Some('\''), Some('l'), Some('l')) => q + 3,
            _ => q,
        };
    }
    if is_number(c) {
        return run(p, &is_number).min(p + 3);
    }
    let other = |c: char| !(is_space(c) || is_letter(c) || is_number(c));
    let from = p + usize::from(c == ' ');
    if is(from, &other) {
        return run(run(from, &other), &line);
    }
    let spaces = run(p, &is_space);
    match (p..spaces).rev().find(|q| line(cs[*q])) {
        Some(last) => last + 1,
        None if spaces - p > 1 && spaces < cs.len() => spaces - 1,
        None if spaces > p => spaces,
        None => p + 1,
    }
}

/// The pieces of `cs`, as ranges of characters, in order.
pub fn pieces(cs: &[char]) -> Vec<Range<usize>> {
    let (mut out, mut p) = (Vec::new(), 0);
    while p < cs.len() {
        let q = next(cs, p);
        out.push(p..q);
        p = q;
    }
    out
}
