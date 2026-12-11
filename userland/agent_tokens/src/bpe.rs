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

//! Text to token ids and back: special tokens matched whole, the rest split
//! by the pre-tokenizer, the bytes of each piece written as characters and merged
//! pair by pair, lowest rank first, until no ranked pair is left.

use alloc::string::String;
use alloc::vec::Vec;

use crate::bytes;
use crate::pre::qwen2;
use crate::vocab::Vocab;

impl Vocab {
    /// `text` with the text of every special token matched as that token: for
    /// text the program writes itself, never for what a model or a person
    /// said.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::new();
        let mut rest = text;
        while !rest.is_empty() {
            let next = rest.char_indices().find_map(|(at, _)| {
                self.special
                    .iter()
                    // The text of an empty token is at every place and takes up
                    // none: matched, the encoder would never move on.
                    .find(|(t, _)| !t.is_empty() && rest[at..].starts_with(t.as_str()))
                    .map(|(t, id)| (at, t.len(), *id))
            });
            let (plain, after) = match next {
                Some((at, len, id)) => {
                    out.extend(self.plain(&rest[..at]));
                    out.push(id);
                    (None, &rest[at + len..])
                }
                None => (Some(rest), ""),
            };
            if let Some(p) = plain {
                out.extend(self.plain(p));
            }
            rest = after;
        }
        out
    }

    /// `text` as plain text, special tokens' text and all: what a message
    /// body is encoded as, so no body can spell a token only the template
    /// may write.
    pub fn plain(&self, text: &str) -> Vec<u32> {
        qwen2(text)
            .into_iter()
            .flat_map(|piece| self.merge(&bytes::encode(piece.as_bytes())))
            .collect()
    }

    fn merge(&self, word: &str) -> Vec<u32> {
        let mut parts: Vec<String> = word.chars().map(String::from).collect();
        loop {
            let best = parts
                .windows(2)
                .enumerate()
                .filter_map(|(i, w)| self.ranks.get(&(w[0].clone(), w[1].clone())).map(|r| (*r, i)))
                .min();
            let Some((_, i)) = best else { break };
            let joined = [parts[i].as_str(), parts[i + 1].as_str()].concat();
            parts.splice(i..i + 2, [joined]);
        }
        parts.iter().filter_map(|p| self.ids.get(p).copied()).collect()
    }

    /// The bytes a run of ids stands for; a special token is its own text.
    pub fn decode(&self, ids: &[u32]) -> Vec<u8> {
        let mut out = Vec::new();
        for id in ids {
            let Some(t) = self.tokens.get(*id as usize) else { continue };
            match self.is_special(*id) {
                true => out.extend_from_slice(t.as_bytes()),
                false => out.extend(bytes::decode(t)),
            }
        }
        out
    }
}
