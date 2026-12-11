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
//! Text to tokens and back, as the tokenizer of llama.cpp does it for a GGUF
//! byte-level vocabulary: BOS when the vocabulary asks for it, special
//! tokens named outright, the rest pre-tokenized and split by BPE.

use crate::special::{partition, Piece};
use crate::vocab::{Vocab, CONTROL, USER_DEFINED};
use crate::{bpe, bytes, pre, TextError};
use alloc::vec::Vec;
use core::ops::Range;
use tide_engine::gguf::Gguf;

pub struct Tokenizer {
    pub vocab: Vocab,
    specials: Vec<u32>,
}

impl Tokenizer {
    pub fn read(g: &Gguf) -> Result<Tokenizer, TextError> {
        let vocab = Vocab::read(g)?;
        let specials = vocab.specials();
        Ok(Tokenizer { vocab, specials })
    }

    /// The tokens of `text`, BOS first when the vocabulary adds it.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        self.encode_marked(text, &[])
    }

    /// `encode`, with no special token read inside a range of `plain`: the
    /// ranges `Template::render_marked` gives for what each speaker wrote.
    pub fn encode_marked(&self, text: &str, plain: &[Range<usize>]) -> Vec<u32> {
        let v = &self.vocab;
        let mut out = Vec::new();
        if let (true, Some(bos)) = (v.add_bos, v.bos) {
            out.push(bos);
        }
        let named: Vec<(u32, &str)> =
            self.specials.iter().map(|i| (*i, v.texts[*i as usize].as_str())).collect();
        for p in partition(text, &named, plain) {
            match p {
                Piece::Token(id) => out.push(id),
                Piece::Text(r) => {
                    for w in pre::split(&text[r], v.pre) {
                        bpe::word(v, w, &mut out);
                    }
                }
            }
        }
        out
    }

    /// The bytes `tokens` stand for; control tokens stand for none.
    pub fn decode(&self, tokens: &[u32]) -> Vec<u8> {
        let mut out = Vec::new();
        for t in tokens {
            let Some(text) = self.vocab.texts.get(*t as usize) else { continue };
            match self.vocab.types[*t as usize] {
                CONTROL => {}
                USER_DEFINED => out.extend_from_slice(text.as_bytes()),
                _ => {
                    for c in text.chars() {
                        match bytes::byte_of(c) {
                            Some(b) => out.push(b),
                            None => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
                        }
                    }
                }
            }
        }
        out
    }

    /// Whether `token` ends a turn.
    pub fn ends(&self, token: u32) -> bool {
        self.vocab.ends.binary_search(&token).is_ok()
    }
}
