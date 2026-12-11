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
//! BPE on one word: its bytes as their characters' tokens, then the pair of
//! neighbours with the lowest merge rank merged, the leftmost on a tie,
//! until no neighbours merge, as llama.cpp queue of pairs does it.

use crate::vocab::Vocab;
use alloc::string::String;
use alloc::vec::Vec;

pub fn word(v: &Vocab, w: &str, out: &mut Vec<u32>) {
    // The tokenizer of Llama 3 takes a word that is a token as that token.
    if v.pre == crate::pre::Pre::Llama3 {
        let text: String = w.bytes().map(crate::bytes::char_of).collect();
        if let Some(id) = v.ids.get(&text) {
            out.push(*id);
            return;
        }
    }
    // A str holds only bytes UTF-8 uses, and each of those has a token.
    let mut s: Vec<u32> = w.bytes().filter_map(|b| v.byte_ids[b as usize]).collect();
    loop {
        let best = s
            .windows(2)
            .enumerate()
            .filter_map(|(at, p)| v.merges.get(&(p[0], p[1])).map(|(rank, id)| (*rank, at, *id)))
            .min();
        let Some((_, at, id)) = best else { break };
        s[at] = id;
        s.remove(at + 1);
    }
    out.extend(s);
}
