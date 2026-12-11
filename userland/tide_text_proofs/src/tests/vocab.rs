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
//! Vocabularies written for the proofs, and what a vocabulary must hold:
//! the byte-level model, a known pre-tokenizer, and a token for each byte.

use crate::gguf::{file, Meta};
use tide_engine::gguf::Gguf;
use tide_text::{TextError, Tokenizer};

/// The bytes_to_unicode of GPT-2, written as its reference writes it.
pub fn byte_chars() -> Vec<char> {
    let mut bs: Vec<u32> =
        (b'!' as u32..=b'~' as u32).chain(0xA1..=0xAC).chain(0xAE..=0xFF).collect();
    let mut cs = bs.clone();
    let mut n = 0;
    for b in 0..256u32 {
        if !bs.contains(&b) {
            bs.push(b);
            cs.push(256 + n);
            n += 1;
        }
    }
    let mut out = vec!['\0'; 256];
    for (b, c) in bs.iter().zip(cs) {
        out[*b as usize] = char::from_u32(c).unwrap();
    }
    out
}

/// A byte-level text: what the vocabulary stores for `s`.
pub fn level(s: &str) -> String {
    let chars = byte_chars();
    s.bytes().map(|b| chars[b as usize]).collect()
}

/// The 256 byte tokens (id = byte), then `words`, then `specials` as
/// control tokens; `merges` are pairs of plain texts.
pub fn vocab(
    pre: &str,
    words: &[&str],
    merges: &[(&str, &str)],
    specials: &[&str],
    add_bos: Option<bool>,
) -> Vec<u8> {
    let mut tokens: Vec<String> = byte_chars().iter().map(|c| c.to_string()).collect();
    tokens.extend(words.iter().map(|w| level(w)));
    let mut types = vec![1; tokens.len()];
    tokens.extend(specials.iter().map(|s| s.to_string()));
    types.resize(tokens.len(), 3);
    let merges = merges.iter().map(|(a, b)| format!("{} {}", level(a), level(b))).collect();
    let mut meta = vec![
        ("tokenizer.ggml.model", Meta::Str("gpt2")),
        ("tokenizer.ggml.pre", Meta::Str(pre)),
        ("tokenizer.ggml.tokens", Meta::Strs(tokens)),
        ("tokenizer.ggml.token_type", Meta::I32s(types)),
        ("tokenizer.ggml.merges", Meta::Strs(merges)),
        ("tokenizer.ggml.bos_token_id", Meta::U32(256 + words.len() as u32)),
        ("tokenizer.ggml.eos_token_id", Meta::U32(256 + words.len() as u32)),
    ];
    if let Some(b) = add_bos {
        meta.push(("tokenizer.ggml.add_bos_token", Meta::Bool(b)));
    }
    file(&meta)
}

pub fn open(bytes: &[u8]) -> Result<Tokenizer, TextError> {
    Tokenizer::read(&Gguf::parse(bytes).unwrap())
}

#[test]
fn what_a_vocabulary_must_hold() {
    assert!(open(&vocab("qwen2", &[], &[], &[], None)).is_ok());
    assert!(open(&vocab("deepseek-r1-qwen", &[], &[], &[], None)).is_ok());
    assert_eq!(open(&vocab("falcon", &[], &[], &[], None)).err(), Some(TextError::Unknown));
    let llama = open(&vocab("llama-bpe", &[], &[], &["<s>"], None)).unwrap();
    assert_eq!(llama.encode("a"), [256, 97], "Llama 3 adds BOS unless told not to");
    let qwen = open(&vocab("qwen2", &[], &[], &["<s>"], None)).unwrap();
    assert_eq!(qwen.encode("a"), [97], "Qwen2 adds none unless told to");
    let told = open(&vocab("qwen2", &[], &[], &["<s>"], Some(true))).unwrap();
    assert_eq!(told.encode("a"), [256, 97]);
    // A vocabulary missing a byte token cannot spell every text.
    let mut bytes = vocab("qwen2", &[], &[], &[], None);
    let at = bytes.windows(2).position(|w| w == "Ā".as_bytes()).unwrap();
    bytes[at..at + 2].copy_from_slice("Ă".as_bytes());
    assert_eq!(open(&bytes).err(), Some(TextError::Malformed));
}
