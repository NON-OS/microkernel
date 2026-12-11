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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! The SmolLM pre-tokenizer, as llama.cpp cascades it: every number
//! character a word of its own (`\p{N}`), then each run between them cut
//! by the GPT-2 pattern, the first alternative that matches taken: an
//! apostrophe and s, t, re, ve, m, ll or d, in lower case alone; a space
//! or none and letters (`\p{L}+`); a space or none and characters that are
//! neither space, letter nor number; whitespace not followed by a
//! character that is not space (`\s+(?!\S)`); whitespace.

use crate::unicode::{is_letter, is_number, is_space};
use alloc::vec::Vec;

/// The words of the characters `cs` (index and character), as character
/// ranges, in order; together they are the whole of `cs`.
pub fn pieces(cs: &[char]) -> Vec<core::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if is_number(cs[i]) {
            out.push(i..i + 1);
            i += 1;
            continue;
        }
        let end = (i..cs.len()).find(|&k| is_number(cs[k])).unwrap_or(cs.len());
        let mut k = i;
        while k < end {
            let n = word(&cs[k..end]);
            out.push(k..k + n);
            k += n;
        }
        i = end;
    }
    out
}

/// The length of the GPT-2 word at the start of `cs`, at least 1.
fn word(cs: &[char]) -> usize {
    let c = |k: usize| cs.get(k).copied();
    let is = |k: usize, f: fn(char) -> bool| c(k).is_some_and(f);
    let run = |mut k: usize, f: fn(char) -> bool| {
        while is(k, f) {
            k += 1;
        }
        k
    };
    let other = |x: char| !is_space(x) && !is_letter(x) && !is_number(x);
    if c(0) == Some('\'') {
        match (c(1), c(2)) {
            (Some('s' | 't' | 'm' | 'd'), _) => return 2,
            (Some('r' | 'v'), Some('e')) | (Some('l'), Some('l')) => return 3,
            _ => {}
        }
    }
    let from = usize::from(c(0) == Some(' ') && is(1, is_letter));
    if is(from, is_letter) {
        return run(from, is_letter);
    }
    let from = usize::from(c(0) == Some(' ') && is(1, other));
    if is(from, other) {
        return run(from, other);
    }
    let end = run(0, is_space);
    match end {
        0 => 1,
        n if n == cs.len() || n == 1 => n,
        n => n - 1,
    }
}
