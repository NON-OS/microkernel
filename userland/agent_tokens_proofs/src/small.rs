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

//! A byte-level vocabulary of a few tokens: every byte, three merges, and
//! the ChatML specials, laid out as a GGUF file would give them.

use agent_tokens::bytes::to_char;
use agent_tokens::texts::Texts;
use agent_tokens::Vocab;

pub const IM_START: u32 = 256;
pub const IM_END: u32 = 257;
pub const EOS: u32 = 258;

/// Merges in rank order: "h"+"e", "he"+"l", then "Ġ"+"w" (a space and w).
pub const MERGES: [(&str, &str); 3] = [("h", "e"), ("he", "l"), ("Ġ", "w")];

pub fn small(arch: &str) -> Vocab {
    let mut tokens: Vec<String> = (0..=255u8).map(|b| to_char(b).to_string()).collect();
    tokens.extend(["<|im_start|>", "<|im_end|>", "<|endoftext|>"].map(String::from));
    tokens.extend(MERGES.iter().map(|(a, b)| format!("{a}{b}")));
    let texts = |list: Vec<String>| Texts::of(list.iter()).unwrap_or_else(|| panic!("few texts"));
    let merges = texts(MERGES.iter().map(|(a, b)| format!("{a} {b}")).collect());
    let special = vec![
        ("<|endoftext|>".into(), EOS),
        ("<|im_start|>".into(), IM_START),
        ("<|im_end|>".into(), IM_END),
    ];
    Vocab { tokens: texts(tokens), merges, special, eos: EOS, arch: arch.into() }
}
