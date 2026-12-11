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
//! The engine proofs' tiny Qwen2 model, with a vocabulary written into its
//! GGUF: 64 tokens, each one byte-level character, the ChatML specials among
//! them and no merges. Enough for the Tide backend to read, tokenize, run
//! and decode, so the backend is proved on Tide itself, not a stand-in.

use crate::tiny::model;
use agent_tokens::bytes::to_char;

/// The bytes the vocabulary covers; any other is not in it.
pub const BYTES: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789 \n.,:=()_";
const SPECIALS: [&str; 3] = ["<|im_start|>", "<|im_end|>", "<|endoftext|>"];

fn put_str(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u64).to_le_bytes());
    out.extend_from_slice(s);
}

/// The tokens: the covered bytes, filler up to 61, then the three specials.
pub fn tokens() -> Vec<String> {
    let mut t: Vec<String> = BYTES.iter().map(|b| to_char(*b).to_string()).collect();
    let fill = (0..).map(|i| format!("<unused{i}>")).take(61 - t.len());
    t.extend(fill);
    t.extend(SPECIALS.map(String::from));
    t
}

/// The tiny Qwen2 model, seeded `seed`, with the vocabulary added.
pub fn tiny_with_vocab(seed: u64) -> Vec<u8> {
    let file = model("qwen2", seed);
    let u64_at = |at: usize| u64::from_le_bytes(file[at..at + 8].try_into().unwrap_or([0; 8]));
    let (tensors, kvs) = (u64_at(8), u64_at(16));
    // Walk past the metadata of the model (strings, u32 and f32 only) and
    // its tensor infos, to find where each section ends.
    let mut at = 24;
    for _ in 0..kvs {
        at += 8 + u64_at(at) as usize;
        let ty = u32::from_le_bytes(file[at..at + 4].try_into().unwrap_or([0; 4]));
        at += 4 + if ty == 8 { 8 + u64_at(at + 4) as usize } else { 4 };
    }
    let kv_end = at;
    for _ in 0..tensors {
        at += 8 + u64_at(at) as usize;
        let dims = u32::from_le_bytes(file[at..at + 4].try_into().unwrap_or([0; 4])) as usize;
        at += 4 + 8 * dims + 4 + 8;
    }
    let (infos_end, data) = (at, &file[at.div_ceil(32) * 32..]);
    let tokens = tokens();
    let mut extra = Vec::new();
    let mut kv = |key: &str, ty: u32, body: Vec<u8>| {
        put_str(&mut extra, key.as_bytes());
        extra.extend_from_slice(&ty.to_le_bytes());
        extra.extend_from_slice(&body);
    };
    let text = |s: &str| [&(s.len() as u64).to_le_bytes()[..], s.as_bytes()].concat();
    let array = |elem: u32, n: usize, body: Vec<u8>| {
        [&elem.to_le_bytes()[..], &(n as u64).to_le_bytes(), &body].concat()
    };
    kv("tokenizer.ggml.model", 8, text("gpt2"));
    kv("tokenizer.ggml.pre", 8, text("qwen2"));
    kv(
        "tokenizer.ggml.tokens",
        9,
        array(8, tokens.len(), tokens.iter().flat_map(|t| text(t)).collect()),
    );
    let kinds: Vec<u8> =
        (0..tokens.len()).flat_map(|i| (if i >= 61 { 3i32 } else { 1 }).to_le_bytes()).collect();
    kv("tokenizer.ggml.token_type", 9, array(5, tokens.len(), kinds));
    kv("tokenizer.ggml.merges", 9, array(8, 0, Vec::new()));
    kv("tokenizer.ggml.eos_token_id", 4, 63u32.to_le_bytes().to_vec());
    let mut out = file[..16].to_vec();
    out.extend_from_slice(&(kvs + 6).to_le_bytes());
    out.extend_from_slice(&file[24..kv_end]);
    out.extend_from_slice(&extra);
    out.extend_from_slice(&file[kv_end..infos_end]);
    out.resize(out.len().div_ceil(32) * 32, 0);
    out.extend_from_slice(data);
    out
}
