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
//! BPE with Qwen2 pre-tokenizer is read; any other is refused by name. A model
//! has hundreds of thousands of tokens and merges: they are kept in a few
//! large blocks (texts.rs), so a model closes as fast as it opens.

use alloc::string::String;
use alloc::vec::Vec;

use tide_engine::gguf::Gguf;

use crate::texts::Texts;

#[derive(Debug, PartialEq, Eq)]
pub enum VocabError {
    /// A key the vocabulary needs is missing or malformed.
    Missing(&'static str),
    /// A tokenizer this reader does not implement: its model and pre-tokenizer.
    Unsupported(String, String),
}

pub struct Vocab {
    /// The text of each token, by its id.
    pub tokens: Texts,
    /// The two sides of each merge with a space between, by its rank: a
    /// lower rank merges first.
    pub merges: Texts,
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
        let strings = |k: &'static str| {
            let list = g.strings(k.as_bytes()).map_err(|_| VocabError::Missing(k))?;
            Texts::of(list.map(String::from_utf8_lossy)).ok_or(VocabError::Missing(k))
        };
        let tokens = strings("tokenizer.ggml.tokens")?;
        let kinds: Vec<i32> = g
            .i32s(b"tokenizer.ggml.token_type")
            .map_err(|_| VocabError::Missing("tokenizer.ggml.token_type"))?
            .collect();
        let merges = strings("tokenizer.ggml.merges")?;
        if merges.iter().any(|m| !m.contains(' ')) {
            return Err(VocabError::Missing("tokenizer.ggml.merges"));
        }
        let mut special: Vec<(String, u32)> = tokens
            .iter()
            .zip(&kinds)
            .enumerate()
            // A special token with no text cannot be matched in any text.
            .filter(|(_, (t, k))| matches!(**k, CONTROL | USER_DEFINED) && !t.is_empty())
            .map(|(i, (t, _))| (String::from(t), i as u32))
            .collect();
        special.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.1.cmp(&b.1)));
        let eos = g
            .u32(b"tokenizer.ggml.eos_token_id")
            .map_err(|_| VocabError::Missing("tokenizer.ggml.eos_token_id"))?;
        Ok(Vocab { tokens, merges, special, eos, arch: text("general.architecture")? })
    }

    /// The text of token `id`.
    pub fn token(&self, id: u32) -> Option<&str> {
        self.tokens.get(id)
    }

    /// The token whose text is `text`.
    pub fn id(&self, text: &str) -> Option<u32> {
        self.tokens.find([text])
    }

    /// The rank of the merge of `a` and `b`. A piece written as characters
    /// holds no space (bytes.rs), so the one between them parts the two.
    pub fn rank(&self, a: &str, b: &str) -> Option<u32> {
        self.merges.find([a, " ", b])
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
