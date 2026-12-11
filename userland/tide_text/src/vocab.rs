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
//! A byte-level BPE vocabulary as a GGUF file carries it: each token text
//! and type, the merges in rank order, the special ids, and the
//! pre-tokenizer it was trained with.

use crate::bytes::char_of;
use crate::pre::Pre;
use crate::TextError;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use tide_engine::gguf::Gguf;

/// Token types, as `tokenizer.ggml.token_type` numbers them.
pub const UNKNOWN: i32 = 2;
pub const CONTROL: i32 = 3;
pub const USER_DEFINED: i32 = 4;

/// Texts that end a turn wherever a vocabulary has them as tokens.
const ENDS: [&str; 9] = [
    "<|eot_id|>",
    "<|eom_id|>",
    "<|im_end|>",
    "<|end|>",
    "<end_of_turn>",
    "<|endoftext|>",
    "<EOT>",
    "_<EOT>",
    "<\u{FF5C}end\u{2581}of\u{2581}sentence\u{FF5C}>",
];

pub struct Vocab {
    pub texts: Vec<String>,
    pub types: Vec<i32>,
    pub ids: BTreeMap<String, u32>,
    /// (left, right) -> (rank, merged).
    pub merges: BTreeMap<(u32, u32), (u32, u32)>,
    /// The token of the character of each byte. Bytes no UTF-8 text holds
    /// (0xC0, 0xC1, 0xF5 up) may have none.
    pub byte_ids: [Option<u32>; 256],
    pub pre: Pre,
    pub bos: Option<u32>,
    pub add_bos: bool,
    /// The tokens that end a turn.
    pub ends: Vec<u32>,
}

impl Vocab {
    pub fn read(g: &Gguf) -> Result<Vocab, TextError> {
        if g.str(b"tokenizer.ggml.model").ok() != Some(b"gpt2") {
            return Err(TextError::Unknown);
        }
        let pre = match g.str(b"tokenizer.ggml.pre").map_err(|_| TextError::Unknown)? {
            b"qwen2" | b"deepseek-r1-qwen" => Pre::Qwen2,
            b"llama3" | b"llama-v3" | b"llama-bpe" => Pre::Llama3,
            b"deepseek-llm" => Pre::DeepSeekLlm,
            _ => return Err(TextError::Unknown),
        };
        let texts: Vec<String> = g
            .strings(b"tokenizer.ggml.tokens")
            .map_err(|_| TextError::Malformed)?
            .map(|t| String::from_utf8_lossy(t).into_owned())
            .collect();
        let types: Vec<i32> = match g.i32s(b"tokenizer.ggml.token_type") {
            Ok(t) => t.collect(),
            Err(_) => alloc::vec![1; texts.len()],
        };
        if types.len() != texts.len() || texts.len() > u32::MAX as usize {
            return Err(TextError::Malformed);
        }
        let ids: BTreeMap<String, u32> =
            texts.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect();
        let mut byte_ids = [None; 256];
        for (b, id) in byte_ids.iter_mut().enumerate() {
            *id = ids.get(&char_of(b as u8).to_string()).copied();
            let in_utf8 = !matches!(b, 0xC0 | 0xC1 | 0xF5..=0xFF);
            if in_utf8 && id.is_none() {
                return Err(TextError::Malformed);
            }
        }
        let mut merges = BTreeMap::new();
        for (rank, m) in
            g.strings(b"tokenizer.ggml.merges").map_err(|_| TextError::Malformed)?.enumerate()
        {
            let m = core::str::from_utf8(m).map_err(|_| TextError::Malformed)?;
            let (a, b) = m.split_once(' ').ok_or(TextError::Malformed)?;
            let joined = [a, b].concat();
            if let (Some(l), Some(r), Some(j)) = (ids.get(a), ids.get(b), ids.get(&joined)) {
                merges.entry((*l, *r)).or_insert((rank as u32, *j));
            }
        }
        let id = |key: &[u8]| g.u32(key).ok().filter(|i| (*i as usize) < texts.len());
        let bos = id(b"tokenizer.ggml.bos_token_id");
        let add_bos = match g.bool(b"tokenizer.ggml.add_bos_token") {
            Ok(b) => b,
            Err(_) => pre == Pre::Llama3,
        };
        let mut ends: Vec<u32> =
            [b"tokenizer.ggml.eos_token_id".as_slice(), b"tokenizer.ggml.eot_token_id"]
                .iter()
                .filter_map(|k| id(k))
                .chain(ENDS.iter().filter_map(|t| ids.get(*t).copied()))
                .collect();
        ends.sort_unstable();
        ends.dedup();
        Ok(Vocab { texts, types, ids, merges, byte_ids, pre, bos, add_bos, ends })
    }

    /// The tokens a text may name outright, longest text first.
    pub fn specials(&self) -> Vec<u32> {
        let mut s: Vec<u32> = (0..self.texts.len() as u32)
            .filter(|i| matches!(self.types[*i as usize], UNKNOWN | CONTROL | USER_DEFINED))
            .collect();
        s.sort_by_key(|i| core::cmp::Reverse(self.texts[*i as usize].len()));
        s
    }
}
