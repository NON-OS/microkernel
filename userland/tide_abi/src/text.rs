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
//! The bodies of tokenize and detokenize: text turned into the tokens of an
//! open model and back by the engine, so an agent needs none of its files.
//! Text rides as u32 words, four bytes each, little-endian, the last padded
//! with 0, as abi/engine.toml [text_v1] says.

use crate::{Body, Reader, WireError, Writer};

/// The words that carry `n_bytes` of text.
pub const fn text_words(n_bytes: u32) -> u32 {
    n_bytes.div_ceil(4)
}

/// `bytes` packed into `out`, which holds exactly `text_words` words.
pub fn pack_text(bytes: &[u8], out: &mut [u32]) -> Result<(), WireError> {
    if out.len() != text_words(bytes.len() as u32) as usize {
        return Err(WireError::BadValue);
    }
    for (w, chunk) in out.iter_mut().zip(bytes.chunks(4)) {
        let mut b = [0u8; 4];
        b[..chunk.len()].copy_from_slice(chunk);
        *w = u32::from_le_bytes(b);
    }
    Ok(())
}

/// The `n_bytes` of text in `words`, into `out`; refused when the words are
/// not exactly those of `n_bytes` or the padding is not 0.
pub fn unpack_text(words: &[u32], n_bytes: u32, out: &mut [u8]) -> Result<(), WireError> {
    let n = n_bytes as usize;
    if words.len() != text_words(n_bytes) as usize || out.len() != n {
        return Err(WireError::BadValue);
    }
    for (i, w) in words.iter().enumerate() {
        for (j, byte) in w.to_le_bytes().iter().enumerate() {
            match out.get_mut(i * 4 + j) {
                Some(o) => *o = *byte,
                None if *byte != 0 => return Err(WireError::BadValue),
                None => {}
            }
        }
    }
    Ok(())
}

/// Text of an open model: the call of tokenize, the reply of detokenize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    pub model: u32,
    /// 0: the text as it is; 1: one user turn of the chat template.
    pub chat: u32,
    pub n_bytes: u32,
}

impl Body for Text {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.model)?;
        w.u32(self.chat)?;
        w.u32(self.n_bytes)?;
        w.u32(0)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let t = Text { model: r.u32()?, chat: r.u32()?, n_bytes: r.u32()? };
        if r.u32()? != 0 || t.chat > 1 {
            return Err(WireError::BadValue);
        }
        Ok(t)
    }

    fn tails(&self) -> [u32; 2] {
        [text_words(self.n_bytes), 0]
    }
}

/// The reply of tokenize: the tokens of the text, then those that end a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextTokens {
    pub n_tokens: u32,
    pub n_stop: u32,
}

impl Body for TextTokens {
    const SIZE: usize = 8;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.n_tokens)?;
        w.u32(self.n_stop)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        Ok(TextTokens { n_tokens: r.u32()?, n_stop: r.u32()? })
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_tokens, self.n_stop]
    }
}

/// The call of detokenize: tokens of an open model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ids {
    pub model: u32,
    pub n_tokens: u32,
}

impl Body for Ids {
    const SIZE: usize = 8;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.model)?;
        w.u32(self.n_tokens)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        Ok(Ids { model: r.u32()?, n_tokens: r.u32()? })
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_tokens, 0]
    }
}
