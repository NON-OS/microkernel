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
//! The merges of a vocabulary, read from the GGUF metadata in rank order.

use crate::TextError;
use alloc::collections::BTreeMap;
use alloc::string::String;
use tide_engine::gguf::Gguf;

/// (left, right) -> (rank, merged).
pub(crate) type Merges = BTreeMap<(u32, u32), (u32, u32)>;

/// Each merge of two known tokens into a known token, keyed by the pair:
/// its rank and the merged id. The first rank of a pair holds; a merge
/// naming a token the vocabulary lacks is skipped.
pub(crate) fn read(
    g: &Gguf,
    ids: &BTreeMap<String, u32>,
) -> Result<Merges, TextError> {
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
    Ok(merges)
}
