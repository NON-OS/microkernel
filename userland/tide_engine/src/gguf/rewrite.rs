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
//! A smaller model written from a mixture of experts: every layer keeps
//! the experts it is given, in order, the rows of its router for them and their
//! rows of each expert tensor, and every other tensor whole; the header
//! says how many experts a layer has. The result is a header and the
//! ranges of the source to copy after it, so a host streams the new file
//! out without holding the model.

use super::file::Gguf;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Zeros(u64),
    /// `len` bytes of the source span from `from`.
    Copy {
        from: u64,
        len: u64,
    },
}

pub struct Rewrite {
    pub header: Vec<u8>,
    pub pieces: Vec<Piece>,
}

impl Rewrite {
    pub fn len(&self) -> u64 {
        self.header.len() as u64
            + self
                .pieces
                .iter()
                .map(|p| match p {
                    Piece::Zeros(n) | Piece::Copy { len: n, .. } => *n,
                })
                .sum::<u64>()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub(super) fn string(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u64).to_le_bytes());
    out.extend_from_slice(s);
}

impl Gguf {
    /// The header up to the tensors: every metadata entry but the split
    /// ones, the expert count `k`.
    pub(super) fn entries_with(&self, count_key: &[u8], k: usize) -> Vec<u8> {
        let mut h = Vec::from(*b"GGUF");
        h.extend_from_slice(&3u32.to_le_bytes());
        h.extend_from_slice(&(self.tensors.len() as u64).to_le_bytes());
        let kept: Vec<usize> = (0..self.meta.len())
            .filter(|i| !self.head[self.meta[*i].0.clone()].starts_with(b"split."))
            .collect();
        h.extend_from_slice(&(kept.len() as u64).to_le_bytes());
        for i in kept {
            let key = &self.head[self.meta[i].0.clone()];
            if key == count_key {
                string(&mut h, key);
                h.extend_from_slice(&4u32.to_le_bytes());
                h.extend_from_slice(&(k as u32).to_le_bytes());
            } else {
                h.extend_from_slice(&self.head[self.entries[i].clone()]);
            }
        }
        h
    }
}
