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

//! The vocabulary of a model from its GGUF file: the token strings, their kinds,
//! the BPE merges in rank order and the end-of-text token. Only byte-level
//! BPE with Qwen2 pre-tokenizer is read; any other is refused by name.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use tide_engine::gguf::Gguf;

#[derive(Debug, PartialEq, Eq)]
pub enum VocabError {
    /// A key the vocabulary needs is missing or malformed.
    Missing(&'static str),
    /// A tokenizer this reader does not implement: its model and pre-tokenizer.
    Unsupported(String, String),
}

pub struct Vocab {
    pub tokens: Vec<String>,
    pub ids: BTreeMap<String, u32>,
    /// The rank of each merge: a lower rank merges first.
    pub ranks: BTreeMap<(String, String), u32>,
    /// Control and user-defined tokens, matched whole in text, longest first.
    pub special: Vec<(String, u32)>,
    pub eos: u32,
    /// The architecture of the model, as its file names it.
    pub arch: String,
}

const CONTROL: i32 = 3;
const USER_DEFINED: i32 = 4;

impl Vocab {
    pub fn read(g: &Gguf) -> Result<Vocab, VocabError> {
        let text = |k: &'static str| {
            g.str(k.as_bytes())
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .map_err(|_| VocabError::Missing(k))
        };
        let (model, pre) = (text("tokenizer.ggml.model")?, text("tokenizer.ggml.pre")?);
        if model != "gpt2" || pre != "qwen2" {
            return Err(VocabError::Unsupported(model, pre));
        }
        let strings = |k: &'static str| -> Result<Vec<String>, VocabError> {
            Ok(g.strings(k.as_bytes())
                .map_err(|_| VocabError::Missing(k))?
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .collect())
        };
        let tokens = strings("tokenizer.ggml.tokens")?;
        let kinds: Vec<i32> = g
            .i32s(b"tokenizer.ggml.token_type")
            .map_err(|_| VocabError::Missing("tokenizer.ggml.token_type"))?
            .collect();
        let mut ranks = BTreeMap::new();
        for (rank, m) in strings("tokenizer.ggml.merges")?.into_iter().enumerate() {
            let (a, b) = m.split_once(' ').ok_or(VocabError::Missing("tokenizer.ggml.merges"))?;
            ranks.insert((String::from(a), String::from(b)), rank as u32);
        }
        let ids = tokens.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect();
        let mut special: Vec<(String, u32)> = tokens
            .iter()
            .zip(&kinds)
            .enumerate()
            // A special token with no text cannot be matched in any text.
            .filter(|(_, (t, k))| matches!(**k, CONTROL | USER_DEFINED) && !t.is_empty())
            .map(|(i, (t, _))| (t.clone(), i as u32))
            .collect();
        special.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.1.cmp(&b.1)));
        let eos = g
            .u32(b"tokenizer.ggml.eos_token_id")
            .map_err(|_| VocabError::Missing("tokenizer.ggml.eos_token_id"))?;
        Ok(Vocab { tokens, ids, ranks, special, eos, arch: text("general.architecture")? })
    }

    /// A special token id, by its text.
    pub fn special(&self, text: &str) -> Option<u32> {
        self.special.iter().find(|(t, _)| t == text).map(|(_, id)| *id)
    }

    /// Whether `id` is a special token, decoded as its text.
    pub fn is_special(&self, id: u32) -> bool {
        self.special.iter().any(|(_, s)| *s == id)
    }
}
