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
//! DeepSeek cascade of patterns cuts each case where llama.cpp split
//! cuts it, a vocabulary naming `deepseek-llm` takes it, and a vocabulary
//! without tokens for the bytes UTF-8 never holds is still whole.

use super::pre_ds_cases::CASES;
use super::vocab::{byte_chars, open};
use crate::gguf::{file, Meta};
use tide_text::pre::{split, Pre};

#[test]
fn pieces_as_llama_cpp_cuts_them() {
    for (text, pieces) in CASES {
        assert_eq!(split(text, Pre::DeepSeekLlm), *pieces, "{text:?}");
    }
}

#[test]
fn bytes_utf8_never_holds_may_lack_tokens() {
    let never = |b: usize| matches!(b, 0xC0 | 0xC1 | 0xF5..=0xFF);
    let chars = byte_chars();
    let vocab = |skip: &dyn Fn(usize) -> bool| {
        let tokens: Vec<String> =
            (0..256).filter(|b| !skip(*b)).map(|b| chars[b].to_string()).collect();
        file(&[
            ("tokenizer.ggml.model", Meta::Str("gpt2")),
            ("tokenizer.ggml.pre", Meta::Str("deepseek-llm")),
            ("tokenizer.ggml.tokens", Meta::Strs(tokens)),
            ("tokenizer.ggml.merges", Meta::Strs(vec![])),
        ])
    };
    let t = open(&vocab(&never)).unwrap();
    assert_eq!(t.decode(&t.encode("Ωmega 日本 \u{1f44d}")), "Ωmega 日本 \u{1f44d}".as_bytes());
    assert!(open(&vocab(&|b| b == 0xE2)).is_err(), "a byte UTF-8 uses must have its token");
}
