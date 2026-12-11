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
//! A head adapter file and the digest that names it.

use super::head::{Head, RANK};
use alloc::vec::Vec;
use nonos_hash::sha256;

const DOMAIN: &[u8] = b"tide.adapter.v1";

impl Head {
    /// The file of the adapter: DOMAIN, the drafter digest, n_embd and
    /// n_vocab, then A and B as f32 LE. Its SHA-256 names it in receipts.
    pub fn file(&self) -> Vec<u8> {
        let mut out = DOMAIN.to_vec();
        out.extend_from_slice(&self.model_sha256);
        out.extend_from_slice(&(self.n_embd as u32).to_le_bytes());
        out.extend_from_slice(&(self.n_vocab as u32).to_le_bytes());
        self.a.iter().chain(&self.b).for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
        out
    }

    pub fn digest(&self) -> [u8; 32] {
        sha256(&self.file())
    }

    /// The adapter a file holds, if it is one of a drafter of this shape.
    pub fn read(file: &[u8], n_embd: usize, n_vocab: usize) -> Option<Head> {
        let head = DOMAIN.len() + 32 + 8;
        let floats = RANK * n_embd + n_vocab * RANK;
        if file.len() != head + 4 * floats || !file.starts_with(DOMAIN) {
            return None;
        }
        let size = |at: usize| -> Option<usize> {
            Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize)
        };
        if size(DOMAIN.len() + 32)? != n_embd || size(DOMAIN.len() + 36)? != n_vocab {
            return None;
        }
        let model_sha256 = file[DOMAIN.len()..DOMAIN.len() + 32].try_into().ok()?;
        let mut v =
            file[head..].chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let a = v.by_ref().take(RANK * n_embd).collect();
        Some(Head { model_sha256, n_embd, n_vocab, a, b: v.collect() })
    }
}
