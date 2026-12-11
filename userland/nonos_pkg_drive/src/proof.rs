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

//! A file proof digest D: what the kernel attests of a file it read
//! through the drive, every chunk checked, and what it computes again over
//! the bytes a loader hands it, so the two compare. D names the path of the file,
//! the drive serial and the size of the file, each length-prefixed, then one
//! digest per 64 KiB piece of the file counted from its first byte, the last
//! piece as short as it is. Pieces are the file, not the drive
//! chunks, so D is computed the same from the file bytes alone.

use crate::layout::{CHUNK_BYTES, DIGEST_BYTES};

const PROOF: &str = "NONOS package drive 2026-12 file proof";
const PIECE: &str = "NONOS package drive 2026-12 file piece";

/// The bytes of one piece: the chunk size of the drive.
pub const PIECE_BYTES: usize = CHUNK_BYTES as usize;

pub struct FileProof {
    h: blake3::Hasher,
    size: u64,
    fed: u64,
}

impl FileProof {
    pub fn new(path: &[u8], serial: u64, size: u64) -> FileProof {
        let mut h = blake3::Hasher::new_derive_key(PROOF);
        field(&mut h, path);
        field(&mut h, &serial.to_le_bytes());
        field(&mut h, &size.to_le_bytes());
        FileProof { h, size, fed: 0 }
    }

    /// The next piece: PIECE_BYTES, or the rest of the file for the last.
    /// False, and nothing taken, for a piece of the wrong length.
    pub fn piece(&mut self, bytes: &[u8]) -> bool {
        let left = self.size - self.fed;
        if bytes.len() as u64 != left.min(PIECE_BYTES as u64) || left == 0 {
            return false;
        }
        let mut p = blake3::Hasher::new_derive_key(PIECE);
        p.update(bytes);
        self.h.update(p.finalize().as_bytes());
        self.fed += bytes.len() as u64;
        true
    }

    /// D, once every byte of the file was fed; None before.
    pub fn done(self) -> Option<[u8; DIGEST_BYTES]> {
        (self.fed == self.size).then(|| *self.h.finalize().as_bytes())
    }
}

fn field(h: &mut blake3::Hasher, bytes: &[u8]) {
    h.update(&(bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}
