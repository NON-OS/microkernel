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

//! the padded byte table of tier.rs, its `parse`, and tier_words.rs `package`
//! and `argv`, against the `&str` table and the functions tier.rs had
//! before the names left it, copied here as the oracle.

use super::tier::parse;
use super::tier_words::{argv, package};
use alloc::string::String;
use alloc::vec::Vec;

const OLD_TIERS: [&str; 20] = [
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

fn old_parse(word: &[u8]) -> Option<u8> {
    let mut end = word.len();
    while end > 0 && word[end - 1] == 0 {
        end -= 1;
    }
    let word = &word[..end];
    if word.is_empty() {
        return Some(0);
    }
    let mut i = 0;
    while i < OLD_TIERS.len() {
        if OLD_TIERS[i].as_bytes() == word {
            return u8::try_from(i).ok();
        }
        i += 1;
    }
    None
}

fn old_package(index: u8) -> Option<String> {
    Some(alloc::format!("qwen-{}", OLD_TIERS.get(usize::from(index))?))
}

fn old_argv(index: u8) -> Option<Vec<String>> {
    Some(alloc::vec![String::from("run"), old_package(index)?, String::from("cli")])
}

#[test]
fn every_index_names_the_same_program_and_run_as_before() {
    for index in 0..=u8::MAX {
        assert_eq!(package(index), old_package(index), "{index}");
        assert_eq!(argv(index), old_argv(index), "{index}");
    }
}

/// Each word, and each word cut short, run on, padded with NULs, holding a
/// NUL or with a byte changed, parses as it did against the `&str` table.
#[test]
fn every_word_and_its_near_misses_parse_as_before() {
    let mut asked: Vec<Vec<u8>> = alloc::vec![Vec::new(), b"\0".to_vec(), [b'a'; 14].to_vec()];
    for w in OLD_TIERS.iter().map(|w| w.as_bytes()) {
        for cut in 0..=w.len() {
            asked.push(w[..cut].to_vec());
            asked.push([&w[..cut], b"\0", &w[cut..]].concat());
        }
        for extra in [&b"\0"[..], b"\0\0\0", b"x", b"0b", b"\0x"] {
            asked.push([w, extra].concat());
        }
        for at in 0..w.len() {
            let mut changed = w.to_vec();
            changed[at] ^= 0x20;
            asked.push(changed);
        }
    }
    for word in &asked {
        assert_eq!(parse(word), old_parse(word), "{:?}", String::from_utf8_lossy(word));
    }
}
