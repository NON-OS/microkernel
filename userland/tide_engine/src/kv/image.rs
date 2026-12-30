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
//! A cache as bytes, for hibernation: a header naming its format, its
//! shared prefix length and its own positions, then every layer key
//! and value rows, then the SHA-256 of all of it, so a cache that comes back
//! changed is refused. The prefix is not in the image; it is reattached by
//! id.

use super::rows::Rows;
use super::{KvCache, KvFormat};
use crate::tide::IoError;
use alloc::sync::Arc;
use alloc::vec::Vec;
use nonos_hash::sha256;
use tide_abi::KvBits;

const MAGIC: u32 = 0x4B45_4454; // "TDEK"
const HEADER: usize = 40;

fn word(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(w)
}

/// Each layer rows from its `each` bytes of `body`, their room asked of
/// the heap with a call that can fail.
fn fill(layers: &mut [Rows], f: &KvFormat, body: &[u8], each: usize) -> Result<(), IoError> {
    for (rows, chunk) in layers.iter_mut().zip(body.chunks_exact(each.max(1))) {
        *rows = Rows::try_from_raw(f, chunk).ok_or(IoError::Memory)?;
    }
    Ok(())
}

impl KvCache {
    /// The positions of the cache as bytes; None when the heap has no room
    /// for them, asked before a byte is written, so a session the heap
    /// cannot put to sleep stays as it was.
    pub fn image(&self) -> Option<Vec<u8>> {
        let own = self.len() - self.base_len;
        let mut out = Vec::new();
        out.try_reserve_exact(HEADER + self.bytes() + 32).ok()?;
        out.extend_from_slice(&MAGIC.to_le_bytes());
        out.extend_from_slice(&(self.format.bits as u32).to_le_bytes());
        let f = self.format;
        for v in [f.width as u64, f.key_width as u64, self.k.len() as u64, self.base_len as u64] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for rows in self.k.iter().chain(self.v.iter()) {
            out.extend_from_slice(rows.raw(own));
        }
        let digest = sha256(&out);
        out.extend_from_slice(&digest);
        Some(out)
    }

    /// The cache an image holds, on `base` when it was made on a prefix of
    /// that length. Range for an image that is not one this cache could make,
    /// Memory when the heap has no room for its rows, asked with a call
    /// that can fail.
    pub fn from_image(bytes: &[u8], base: Option<Arc<KvCache>>) -> Result<KvCache, IoError> {
        let sealed = bytes.len().checked_sub(32).ok_or(IoError::Range)?;
        let (bytes, digest) = bytes.split_at(sealed);
        if bytes.len() < HEADER
            || sha256(bytes) != digest
            || u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) != MAGIC
        {
            return Err(IoError::Range);
        }
        let bits = KvBits::from_u32(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]))
            .map_err(|_| IoError::Range)?;
        let [width, key_width, layers, base_len] =
            [8, 16, 24, 32].map(|at| word(bytes, at) as usize);
        let format = KvFormat { bits, width, key_width };
        if base.as_ref().map_or(0, |b| b.len()) != base_len
            || base.as_ref().is_some_and(|b| b.format != format)
        {
            return Err(IoError::Range);
        }
        let per_position = format.keys().row_bytes() + format.row_bytes();
        let body = &bytes[HEADER..];
        if layers == 0 || per_position == 0 || !body.len().is_multiple_of(layers * per_position) {
            return Err(IoError::Range);
        }
        let own = body.len() / (layers * per_position);
        let mut c = match base {
            Some(b) => KvCache::on(b),
            None => KvCache::new(format, layers),
        };
        if c.k.len() != layers {
            return Err(IoError::Range);
        }
        let (kb, vb) = (own * format.keys().row_bytes(), own * format.row_bytes());
        let (keys, values) = body.split_at(layers * kb);
        fill(&mut c.k, &format.keys(), keys, kb)?;
        fill(&mut c.v, &format, values, vb)?;
        Ok(c)
    }
}
