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
//! Pre-tokenizers: a text cut into the words BPE then splits, as the GPT-2
//! the pattern of the family cuts it,
//! `(?:'[sS]|'[tT]|'[rR][eE]|'[vV][eE]|'[mM]|'[lL][lL]|'[dD])|
//! [^\r\n\p{L}\p{N}]?\p{L}+|\p{N}{1,D}| ?[^\s\p{L}\p{N}]+[\r\n]*|
//! \s*[\r\n]+|\s+(?!\S)|\s+`, the first alternative that matches taken
//! with its own backtracking. The pattern of Qwen2 takes one digit at a time
//! (D = 1), Llama 3 up to three.

use crate::unicode::{is_letter, is_number, is_space};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pre {
    Qwen2,
    Llama3,
    /// DeepSeek-V2 cascade of patterns (`pre_ds`).
    DeepSeekLlm,
    /// The cascade of patterns of DeepSeek-V3 (`pre_ds3`).
    DeepSeekV3,
    /// The handler llama.cpp runs for Kimi K2 (`pre_kimi`).
    KimiK2,
    /// Each number character alone, then the GPT-2 pattern (`pre_gpt2`).
    SmolLm,
}

/// The words of `text`, in order; together they are the whole text.
pub fn split(text: &str, pre: Pre) -> Vec<&str> {
    let cs: Vec<(usize, char)> = text.char_indices().collect();
    let at = |i: usize| cs.get(i).map_or(text.len(), |c| c.0);
    let digits = match pre {
        Pre::Qwen2 => 1,
        Pre::Llama3 => 3,
        Pre::DeepSeekLlm | Pre::DeepSeekV3 | Pre::KimiK2 | Pre::SmolLm => {
            let chars: Vec<char> = cs.iter().map(|c| c.1).collect();
            let pieces = match pre {
                Pre::SmolLm => crate::pre_gpt2::pieces(&chars),
                Pre::DeepSeekV3 => crate::pre_ds3::pieces(&chars),
                Pre::KimiK2 => crate::pre_kimi::pieces(&chars),
                _ => crate::pre_ds::pieces(&chars),
            };
            return pieces.into_iter().map(|r| &text[at(r.start)..at(r.end)]).collect();
        }
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let n = word(&cs, i, digits);
        out.push(&text[at(i)..at(i + n)]);
        i += n;
    }
    out
}

fn contraction(a: Option<char>, b: Option<char>) -> Option<usize> {
    let lower = |c: Option<char>| c.map(|c| c.to_ascii_lowercase());
    match (lower(a)?, lower(b)) {
        ('s' | 't' | 'm' | 'd', _) => Some(2),
        ('r' | 'v', Some('e')) | ('l', Some('l')) => Some(3),
        _ => None,
    }
}

/// The length in characters of the word starting at `i`, at least 1.
fn word(cs: &[(usize, char)], i: usize, digits: usize) -> usize {
    let c = |k: usize| cs.get(k).map(|x| x.1);
    let is = |k: usize, f: fn(char) -> bool| c(k).is_some_and(f);
    let run = |mut k: usize, f: fn(char) -> bool| {
        while is(k, f) {
            k += 1;
        }
        k
    };
    let newline = |x: char| x == '\r' || x == '\n';
    let other = |x: char| !is_space(x) && !is_letter(x) && !is_number(x);
    if c(i) == Some('\'') {
        if let Some(n) = contraction(c(i + 1), c(i + 2)) {
            return n;
        }
    }
    let lead = is(i, |x| x != '\r' && x != '\n' && !is_letter(x) && !is_number(x));
    let from = if lead && is(i + 1, is_letter) { i + 1 } else { i };
    if is(from, is_letter) {
        return run(from, is_letter) - i;
    }
    if is(i, is_number) {
        let mut k = i;
        while k - i < digits && is(k, is_number) {
            k += 1;
        }
        return k - i;
    }
    let from = if c(i) == Some(' ') && is(i + 1, other) { i + 1 } else { i };
    if is(from, other) {
        return run(run(from, other), newline) - i;
    }
    let end = run(i, is_space);
    if let Some(last) = (i..end).rev().find(|k| is(*k, newline)) {
        return last + 1 - i;
    }
    match end - i {
        n if end == cs.len() || n < 2 => n.max(1),
        n => n - 1,
    }
}
