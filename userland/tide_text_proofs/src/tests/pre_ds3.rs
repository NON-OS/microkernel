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
//! The DeepSeek-V3 cascade of patterns cuts each case where the rendering of
//! the llama.cpp method in pre_ds3_cases.py cuts it, and a vocabulary
//! naming `deepseek-v3` takes it and spells any text back whole.

use super::pre_ds3_cases::CASES;
use super::vocab::{byte_chars, open};
use crate::gguf::{file, Meta};
use tide_text::pre::{split, Pre};

#[test]
fn pieces_as_the_rendered_method_cuts_them() {
    for (text, pieces) in CASES {
        assert_eq!(split(text, Pre::DeepSeekV3), *pieces, "{text:?}");
    }
}

#[test]
fn a_deepseek_v3_vocabulary_spells_text_back() {
    let chars = byte_chars();
    let tokens: Vec<String> = (0..256).map(|b| chars[b].to_string()).collect();
    let t = open(&file(&[
        ("tokenizer.ggml.model", Meta::Str("gpt2")),
        ("tokenizer.ggml.pre", Meta::Str("deepseek-v3")),
        ("tokenizer.ggml.tokens", Meta::Strs(tokens)),
        ("tokenizer.ggml.merges", Meta::Strs(vec![])),
    ]))
    .unwrap();
    for (text, _) in CASES {
        assert_eq!(t.decode(&t.encode(text)), text.as_bytes(), "{text:?}");
    }
}
