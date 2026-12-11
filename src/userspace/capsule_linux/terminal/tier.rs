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

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// Every word a terminal may send. The empty word is the first of them. The
/// names the personality knows the tiers by are these with `qwen-` before
/// them, and those it checks against the table its measurement covers:
/// Qwen2.5 from 0.5B to 32B, Qwen3 from 0.6B to 32B, Qwen3.5 0.8B, Qwen3.6
/// 27B, Qwen3-VL 2B, and Qwen2.5-Coder.
const TIERS: [&str; 20] = [
    "small",
    "medium",
    "large",
    "xlarge",
    "xxl",
    "max",
    "qwen3-0.6b",
    "qwen3-1.7b",
    "qwen3-4b",
    "qwen3-8b",
    "qwen3-14b",
    "qwen3-30b-a3b",
    "qwen3-32b",
    "qwen3.5-0.8b",
    "qwen3.6-27b",
    "vl-2b",
    "coder-1.5b",
    "coder-7b",
    "coder-14b",
    "coder-32b",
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
    let mut i = 0;
    while i < TIERS.len() {
        if TIERS[i].as_bytes() == word {
            return u8::try_from(i).ok();
        }
        i += 1;
    }
    None
}

/// The run request for tier `index`, as the personality reads it with
/// `mk_args`: `run`, the shipped program, and `cli`, which asks for the
/// terminal form of the program rather than its window. The question never
/// travels here; it goes to the stdin of the program.
pub(super) fn argv(index: u8) -> Option<Vec<String>> {
    Some(vec![String::from("run"), package(index)?, String::from("cli")])
}

/// The name the personality knows tier `index` by, its shipped program.
pub(super) fn package(index: u8) -> Option<String> {
    Some(alloc::format!("qwen-{}", TIERS.get(usize::from(index))?))
}
