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

//! Paths in nibbles. A key is the 64 nibbles of a keccak-256; a node path
//! is hex-prefix encoded, its first nibble saying leaf or extension and
//! whether the length is odd. A padding nibble that is not zero, or a flag
//! above 3, is refused, so each path has one encoding.

use crate::error::ProofError;

/// The nibbles of a 32-byte key.
pub const KEY_NIBBLES: usize = 64;

/// Nibble `i` of `bytes`, high nibble first.
pub fn nibble(bytes: &[u8], i: usize) -> Option<u8> {
    let byte = *bytes.get(i / 2)?;
    Some(if i.is_multiple_of(2) { byte >> 4 } else { byte & 0x0f })
}

/// A hex-prefix path: its nibbles start at `first` within `bytes`.
#[derive(Clone, Copy, Debug)]
pub struct HexPath<'a> {
    pub leaf: bool,
    bytes: &'a [u8],
    first: usize,
}

impl<'a> HexPath<'a> {
    pub fn decode(bytes: &'a [u8]) -> Result<HexPath<'a>, ProofError> {
        let lead = *bytes.first().ok_or(ProofError::Node)?;
        let (leaf, odd) = match lead >> 4 {
            0 => (false, false),
            1 => (false, true),
            2 => (true, false),
            3 => (true, true),
            _ => return Err(ProofError::Node),
        };
        if !odd && lead & 0x0f != 0 {
            return Err(ProofError::Node);
        }
        Ok(HexPath { leaf, bytes, first: if odd { 1 } else { 2 } })
    }

    pub fn len(&self) -> usize {
        self.bytes.len().saturating_mul(2).saturating_sub(self.first)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether this path is the `len()` nibbles of `key` from `depth`.
    pub fn matches(&self, key: &[u8; 32], depth: usize) -> bool {
        (0..self.len()).all(|i| {
            let ours = self.first.checked_add(i).and_then(|j| nibble(self.bytes, j));
            let theirs = depth.checked_add(i).and_then(|j| nibble(key, j));
            ours.is_some() && ours == theirs
        })
    }
}
