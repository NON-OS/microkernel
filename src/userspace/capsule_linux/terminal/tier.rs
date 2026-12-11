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

//! The tiers a terminal may ask for, by the word it names each one with.
//! A tier is its index here; the names built from it are those of tier_words.rs.
//! The table is bytes in arrays of one length, not `&str`: Aeneas reads
//! neither a `&'static str` nor a table of borrowed slices.

/// The longest word, `qwen3-30b-a3b`.
pub(super) const LONGEST: usize = 13;

/// Every word a terminal may send, each padded with NULs to `LONGEST`. The
/// empty word is the first of them. The names the personality knows the
/// tiers by are these with `qwen-` before them, and those it checks against
/// the table its measurement covers: Qwen2.5 from 0.5B to 32B, Qwen3 from
/// 0.6B to 32B, Qwen3.5 0.8B, Qwen3.6 27B, Qwen3-VL 2B, and Qwen2.5-Coder.
pub(super) const TIERS: [[u8; LONGEST]; 20] = [
    *b"small\0\0\0\0\0\0\0\0",
    *b"medium\0\0\0\0\0\0\0",
    *b"large\0\0\0\0\0\0\0\0",
    *b"xlarge\0\0\0\0\0\0\0",
    *b"xxl\0\0\0\0\0\0\0\0\0\0",
    *b"max\0\0\0\0\0\0\0\0\0\0",
    *b"qwen3-0.6b\0\0\0",
    *b"qwen3-1.7b\0\0\0",
    *b"qwen3-4b\0\0\0\0\0",
    *b"qwen3-8b\0\0\0\0\0",
    *b"qwen3-14b\0\0\0\0",
    *b"qwen3-30b-a3b",
    *b"qwen3-32b\0\0\0\0",
    *b"qwen3.5-0.8b\0",
    *b"qwen3.6-27b\0\0",
    *b"vl-2b\0\0\0\0\0\0\0\0",
    *b"coder-1.5b\0\0\0",
    *b"coder-7b\0\0\0\0\0",
    *b"coder-14b\0\0\0\0",
    *b"coder-32b\0\0\0\0",
];

/// The tier `word` names, as an index into the allowlist, or `None` for any
/// word outside it. NUL bytes after the word are not part of it.
pub(super) fn parse(word: &[u8]) -> Option<u8> {
    let mut end = word.len();
    while end > 0 && word[end - 1] == 0 {
        end -= 1;
    }
    let word = &word[..end];
    if word.is_empty() {
        return Some(0);
    }
    find(word, 0)
}

/// The first tier from `i` on that `word` names. It recurses, at most the
/// table length deep, where a loop would do: Aeneas stops (Interp.ml,
/// line 609) on a read of the table inside a loop.
fn find(word: &[u8], i: usize) -> Option<u8> {
    if i >= TIERS.len() {
        return None;
    }
    if names(TIERS[i], word) {
        return u8::try_from(i).ok();
    }
    find(word, i + 1)
}

/// Whether `word`, which ends in no NUL, is the padded `entry`: its letters,
/// then NULs. No entry holds a NUL among its letters, so a NUL inside `word`
/// meets a letter, or a later letter of `word` meets the padding.
fn names(entry: [u8; LONGEST], word: &[u8]) -> bool {
    if word.len() > LONGEST {
        return false;
    }
    let mut j = 0;
    let mut same = true;
    while j < LONGEST {
        let b = if j < word.len() { word[j] } else { 0 };
        if entry[j] != b {
            same = false;
        }
        j += 1;
    }
    same
}
