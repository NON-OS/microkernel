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

//! Merging by rank, special tokens matched whole, and decoding back.

use agent_tokens::Vocab;

use crate::small::{small, EOS, IM_END, IM_START};

fn token(v: &Vocab, text: &str) -> u32 {
    v.id(text).unwrap_or_else(|| panic!("no token {text:?}"))
}

#[test]
fn pieces_merge_lowest_rank_first() {
    let v = small("qwen2");
    let he = token(&v, "he");
    let hel = token(&v, "hel");
    let space_w = token(&v, "Ġw");
    assert_eq!(v.encode("hel"), [hel]);
    assert_eq!(v.encode("help"), [hel, u32::from(b'p')]);
    assert_eq!(v.encode("he"), [he]);
    assert_eq!(
        v.encode("hello world"),
        [
            hel,
            u32::from(b'l'),
            u32::from(b'o'),
            space_w,
            u32::from(b'o'),
            u32::from(b'r'),
            u32::from(b'l'),
            u32::from(b'd')
        ]
    );
    assert_eq!(v.encode("eh"), [u32::from(b'e'), u32::from(b'h')], "no merge joins e and h");
}

#[test]
fn special_tokens_are_matched_whole() {
    let v = small("qwen2");
    assert_eq!(
        v.encode("<|im_start|>he<|im_end|><|endoftext|>"),
        [IM_START, token(&v, "he"), IM_END, EOS]
    );
    assert_eq!(v.encode("<|im_sta"), "<|im_sta".bytes().map(u32::from).collect::<Vec<_>>());
}

#[test]
fn ids_decode_to_the_text() {
    let v = small("qwen2");
    for text in ["hello world", "<|im_start|>a\n<|im_end|>", "naïve 日本", "\t\r\n"] {
        assert_eq!(v.decode(&v.encode(text)), text.as_bytes(), "{text:?}");
    }
}

#[test]
fn an_empty_special_token_in_the_file_does_not_hang_the_encoder() {
    let mut v = small("qwen2");
    v.special.push((String::new(), 999));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(v.encode("hello <|im_end|> world"));
    });
    let ids = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap_or_else(|_| panic!("the encoder did not finish"));
    assert!(!ids.contains(&999), "an empty token is never written");
    assert!(ids.contains(&IM_END));
}
