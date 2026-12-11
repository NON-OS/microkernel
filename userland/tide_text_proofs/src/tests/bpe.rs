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
//! BPE merges the lowest-ranked pair first and the leftmost of equals,
//! Llama 3 takes a word that is a token whole, special tokens are cut out
//! of the text, and every text decodes back to itself.

use super::vocab::{open, vocab};

const WORDS: [&str; 6] = ["ll", "el", "he", "hell", "hello", "aa"];
const SPECIALS: [&str; 3] = ["<|im_end|>", "<|im", "<|x|>"];

fn id(word: &str) -> u32 {
    256 + WORDS.iter().position(|w| *w == word).unwrap() as u32
}

fn special(s: &str) -> u32 {
    256 + WORDS.len() as u32 + SPECIALS.iter().position(|w| *w == s).unwrap() as u32
}

#[test]
fn lowest_rank_first_leftmost_on_ties() {
    let merges = [("l", "l"), ("e", "l"), ("h", "e"), ("he", "ll"), ("hell", "o"), ("a", "a")];
    let t = open(&vocab("qwen2", &WORDS, &merges, &[], None)).unwrap();
    assert_eq!(t.encode("hello"), [id("hello")]);
    // "l l" outranks "e l", so "ell" is "e" "ll", not "el" "l".
    assert_eq!(t.encode("ell"), [b'e' as u32, id("ll")]);
    assert_eq!(t.encode("aaa"), [id("aa"), b'a' as u32]);
    let flipped = [("e", "l"), ("l", "l")];
    let t = open(&vocab("qwen2", &WORDS, &flipped, &[], None)).unwrap();
    assert_eq!(t.encode("ell"), [id("el"), b'l' as u32]);
}

#[test]
fn llama3_takes_whole_words() {
    // No merge makes "hello", but Llama 3 finds the word in the vocabulary.
    let t = open(&vocab("llama-bpe", &WORDS, &[], &[], Some(false))).unwrap();
    assert_eq!(t.encode("hello"), [id("hello")]);
    // " hello" is one word, and not a token: its bytes, with no merges.
    assert_eq!(t.encode("hello hello")[1..], [32, 104, 101, 108, 108, 111]);
    let t = open(&vocab("qwen2", &WORDS, &[], &[], None)).unwrap();
    assert_eq!(t.encode("hello").len(), 5);
}

#[test]
fn specials_longest_first() {
    let t = open(&vocab("qwen2", &WORDS, &[], &SPECIALS, None)).unwrap();
    let ids = t.encode("a<|im_end|>b<|im<|x|><|x|>");
    let want = [97, special("<|im_end|>"), 98, special("<|im"), special("<|x|>"), special("<|x|>")];
    assert_eq!(ids, want);
    assert_eq!(t.decode(&ids), b"ab", "control tokens stand for no text");
    assert!(t.ends(special("<|im_end|>")) && !t.ends(special("<|x|>")) && !t.ends(97));
}

#[test]
fn texts_decode_to_themselves() {
    let t = open(&vocab("qwen2", &WORDS, &[("h", "e")], &[], None)).unwrap();
    for text in ["", "hello, world", "日本語 \u{1f44d}\u{1f3fd}\n\t\r  x", "\u{0}\u{7f}\u{ad}é"]
    {
        assert_eq!(t.decode(&t.encode(text)), text.as_bytes(), "{text:?}");
    }
}
