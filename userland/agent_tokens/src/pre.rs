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

//! Splitting text into the pieces BPE merges within, as Qwen2 tokenizer
//! does. Its rule is the regular expression
//!
//! ```text
//! (?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*
//! |\s*[\r\n]+|\s+(?!\S)|\s+
//! ```
//!
//! matched leftmost-first, written out here as a scanner: at each position
//! the first alternative that matches takes its longest match, as the
//! the greedy quantifiers of the expression would. Letters and numbers are Unicode
//! alphabetic and numeric characters.

use alloc::vec::Vec;

fn letter(c: char) -> bool {
    c.is_alphabetic()
}

fn number(c: char) -> bool {
    c.is_numeric()
}

fn space(c: char) -> bool {
    c.is_whitespace()
}

fn newline(c: char) -> bool {
    c == '\r' || c == '\n'
}

/// The text split into pieces, each a slice of it.
pub fn qwen2(text: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let at = |i: usize| chars.get(i).map(|c| c.1);
    let byte = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let end = piece(&at, i, chars.len());
        out.push(&text[byte(i)..byte(end)]);
        i = end;
    }
    out
}

/// Where the piece that starts at `i` ends.
fn piece(at: &dyn Fn(usize) -> Option<char>, i: usize, n: usize) -> usize {
    let run = |from: usize, keep: &dyn Fn(char) -> bool| {
        (from..n).find(|k| !at(*k).is_some_and(keep)).unwrap_or(n)
    };
    if let Some(end) = contraction(at, i) {
        return end;
    }
    let c = at(i).unwrap_or(' ');
    let lead = !newline(c) && !letter(c) && !number(c);
    if letter(c) {
        return run(i, &letter);
    }
    if lead && at(i + 1).is_some_and(letter) {
        return run(i + 1, &letter);
    }
    if number(c) {
        return i + 1;
    }
    let other = |c: char| !space(c) && !letter(c) && !number(c);
    let from = if c == ' ' && at(i + 1).is_some_and(other) { i + 1 } else { i };
    if at(from).is_some_and(other) {
        let end = run(from, &other);
        return run(end, &newline);
    }
    let blank = run(i, &space);
    if let Some(last) = (i..blank).rev().find(|k| at(*k).is_some_and(newline)) {
        return last + 1;
    }
    if blank == n || blank - i == 1 {
        return blank;
    }
    // `\s+(?!\S)`: a run of blanks before a word leaves its last blank to it.
    blank - 1
}

/// ``, `'t`, `'re`, `'ve`, `'m`, `'ll` or `'d`, in either case.
fn contraction(at: &dyn Fn(usize) -> Option<char>, i: usize) -> Option<usize> {
    if at(i)? != '\'' {
        return None;
    }
    let lower = |k: usize| at(k).map(|c| c.to_ascii_lowercase());
    match (lower(i + 1)?, lower(i + 2)) {
        ('r', Some('e')) | ('v', Some('e')) | ('l', Some('l')) => Some(i + 3),
        ('s' | 't' | 'm' | 'd', _) => Some(i + 2),
        _ => None,
    }
}
