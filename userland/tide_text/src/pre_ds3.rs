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
//! The `deepseek-v3` pre-tokenizer of DeepSeek-V3: three patterns in turn, as
//! llama.cpp runs them. `\p{N}{1,3}`; the CJK run
//! `[一-龥぀-ゟ゠-ヿ]+`; then, the first that
//! matches, an ASCII punctuation mark then ASCII letters; a letter run
//! (letters and marks) after at most one char that is no line break,
//! letter, punctuation or symbol; punctuation and symbols after at most
//! one space, then line breaks; spaces through the last line break; spaces
//! not before a non-space; spaces. llama.cpp matches the categories on a
//! text collapsed to one byte per char, in which an ASCII char keeps its
//! own class and a non-ASCII space is a space and nothing else.

use crate::pre_ds::cascade;
use crate::unicode::{is_letter, is_mark, is_number, is_punctuation, is_space, is_symbol};
use alloc::vec::Vec;
use core::ops::Range;

/// A non-ASCII char of category `f`, unless it is a space.
fn wide(c: char, f: fn(char) -> bool) -> bool {
    !c.is_ascii() && !is_space(c) && f(c)
}

fn number(c: char) -> bool {
    c.is_ascii_digit() || wide(c, is_number)
}

fn letter(c: char) -> bool {
    c.is_ascii_alphabetic() || wide(c, is_letter)
}

fn letter_or_mark(c: char) -> bool {
    letter(c) || wide(c, is_mark)
}

fn sign(c: char) -> bool {
    c.is_ascii_punctuation() || wide(c, is_punctuation) || wide(c, is_symbol)
}

fn cjk(c: char) -> bool {
    matches!(c as u32, 0x4E00..=0x9FA5 | 0x3040..=0x30FF)
}

fn line(c: char) -> bool {
    matches!(c, '\r' | '\n')
}

/// The end of the run of `class` from `p`, at most `most` long.
fn run(cs: &[char], p: usize, end: usize, most: usize, class: fn(char) -> bool) -> usize {
    let mut q = p;
    while q < end && q - p < most && class(cs[q]) {
        q += 1;
    }
    q
}

/// The end of the third pattern matched at `p`, its alternatives in order.
fn third(cs: &[char], p: usize, end: usize) -> Option<usize> {
    let c = cs[p];
    let some = |q: usize, from: usize| (q > from).then_some(q);
    if c.is_ascii_punctuation() {
        if let Some(q) = some(run(cs, p + 1, end, usize::MAX, |c| c.is_ascii_alphabetic()), p + 1) {
            return Some(q);
        }
    }
    if !line(c) && !letter(c) && !sign(c) {
        if let Some(q) = some(run(cs, p + 1, end, usize::MAX, letter_or_mark), p + 1) {
            return Some(q);
        }
    }
    if let Some(q) = some(run(cs, p, end, usize::MAX, letter_or_mark), p) {
        return Some(q);
    }
    let from = if c == ' ' { p + 1 } else { p };
    if let Some(q) = some(run(cs, from, end, usize::MAX, sign), from) {
        return Some(run(cs, q, end, usize::MAX, line));
    }
    let spaces = run(cs, p, end, usize::MAX, is_space);
    if let Some(last) = (p..spaces).rev().find(|q| line(cs[*q])) {
        return Some(last + 1);
    }
    match spaces - p {
        0 => None,
        1 => Some(spaces),
        _ if spaces == end => Some(spaces),
        _ => Some(spaces - 1),
    }
}

fn at(rule: usize, cs: &[char], p: usize, end: usize) -> Option<usize> {
    match rule {
        0 => Some(run(cs, p, end, 3, number)).filter(|q| *q > p),
        1 => Some(run(cs, p, end, usize::MAX, cjk)).filter(|q| *q > p),
        _ => third(cs, p, end),
    }
}

/// The pieces of `cs`, as ranges of characters, in order.
pub fn pieces(cs: &[char]) -> Vec<Range<usize>> {
    cascade(cs, 3, &at)
}
