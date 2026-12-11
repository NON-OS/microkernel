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
//! The pre-tokenizer a vocabulary names in `tokenizer.ggml.pre`, by the
//! names llama.cpp gives them.

use crate::pre::Pre;

impl Pre {
    /// The pre-tokenizer of `name`; None for one tide_text lacks.
    pub fn named(name: &[u8]) -> Option<Pre> {
        Some(match name {
            b"qwen2" | b"deepseek-r1-qwen" => Pre::Qwen2,
            b"llama3" | b"llama-v3" | b"llama-bpe" => Pre::Llama3,
            b"deepseek-llm" => Pre::DeepSeekLlm,
            b"deepseek-v3" => Pre::DeepSeekV3,
            b"kimi-k2" => Pre::KimiK2,
            b"smollm" => Pre::SmolLm,
            _ => return None,
        })
    }
}
