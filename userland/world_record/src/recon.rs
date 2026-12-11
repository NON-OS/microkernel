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

//! Range-based reconciliation of two stores' (listing id, rank) sets. The
//! ids are split into 16 buckets by their next 4 bits; the hash of a bucket is
//! BLAKE3 over its sorted pairs. Two machines compare the 16 hashes of a
//! prefix and descend only where they differ, until a bucket holds at most
//! LEAF pairs, which are then sent whole and compared by needs().

use alloc::vec::Vec;

use crate::error::Error;
use crate::store::Store;

pub type Digest = [u8; 32];
/// A bucket this small is sent whole rather than split again.
pub const LEAF: usize = 32;
/// Nibbles in a 32-byte id: no prefix is longer.
pub const DEPTH: usize = 64;

const BUCKET: &str = "NONOS world 2026-12 reconciliation bucket";

fn nibble(id: &[u8; 32], i: usize) -> u8 {
    if i.is_multiple_of(2) { id[i / 2] >> 4 } else { id[i / 2] & 0xF }
}

fn check(prefix: &[u8]) -> Result<(), Error> {
    if prefix.len() > DEPTH || prefix.iter().any(|n| *n > 0xF) {
        return Err(Error::Bounds);
    }
    Ok(())
}

impl Store {
    fn under<'s>(&'s self, prefix: &'s [u8]) -> impl Iterator<Item = ([u8; 32], u128)> + 's {
        self.ranks().into_iter().filter(move |(id, _)| prefix.iter().enumerate().all(|(i, n)| nibble(id, i) == *n))
    }

    /// The pairs under `prefix`, in id order.
    pub fn entries(&self, prefix: &[u8]) -> Result<Vec<([u8; 32], u128)>, Error> {
        check(prefix)?;
        Ok(self.under(prefix).collect())
    }

    pub fn bucket(&self, prefix: &[u8]) -> Result<Digest, Error> {
        check(prefix)?;
        let mut h = blake3::Hasher::new_derive_key(BUCKET);
        self.under(prefix).for_each(|(id, rank)| {
            h.update(&id);
            h.update(&rank.to_le_bytes());
        });
        Ok(*h.finalize().as_bytes())
    }

    /// The 16 hashes of `prefix` children: what one round sends.
    pub fn summary(&self, prefix: &[u8]) -> Result<[Digest; 16], Error> {
        check(prefix)?;
        if prefix.len() == DEPTH {
            return Err(Error::Bounds);
        }
        let mut out = [[0u8; 32]; 16];
        let mut child = prefix.to_vec();
        child.push(0);
        for (c, slot) in out.iter_mut().enumerate() {
            *child.last_mut().unwrap_or(&mut 0) = c as u8;
            *slot = self.bucket(&child)?;
        }
        Ok(out)
    }
}

/// The children whose hashes differ.
pub fn differing(ours: &[Digest; 16], theirs: &[Digest; 16]) -> Vec<u8> {
    (0..16u8).filter(|c| ours[*c as usize] != theirs[*c as usize]).collect()
}

/// For the pairs of one bucket on each side: the ids to send (held here with a
/// higher rank, or only here), and the ids to ask for (the other way).
pub fn needs(ours: &[([u8; 32], u128)], theirs: &[([u8; 32], u128)]) -> (Vec<[u8; 32]>, Vec<[u8; 32]>) {
    let seq = |set: &[([u8; 32], u128)], id: &[u8; 32]| set.iter().find(|(i, _)| i == id).map(|(_, s)| *s);
    let send = ours.iter().filter(|(id, s)| seq(theirs, id).is_none_or(|t| *s > t)).map(|(id, _)| *id).collect();
    let want = theirs.iter().filter(|(id, s)| seq(ours, id).is_none_or(|o| *s > o)).map(|(id, _)| *id).collect();
    (send, want)
}
