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

//! `MeasuredImage`: an image and the BLAKE3 digest of exactly its bytes,
//! taken together over a copy the kernel owns. Every check that can start a
//! program reads one and returns a verdict made from it, and the start maps
//! the bytes of the image only for a verdict of that same digest.

use super::super::proved::Proved;
use crate::security::dev_roots::Authority;

/// An image a spawn may map, with the digest every check of it reads.
pub struct MeasuredImage<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) digest: [u8; 32],
}

impl<'a> MeasuredImage<'a> {
    /// Measure `bytes`, a copy the kernel owns that no caller can write while
    /// the spawn reads it, so the digest stays that of the bytes mapped.
    #[must_use]
    pub fn of(bytes: &'a [u8]) -> Self {
        Self { bytes, digest: measure(bytes) }
    }

    /// The BLAKE3 digest of the image, the measurement attested under.
    #[must_use]
    pub fn digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// The bytes the digest was taken over.
    #[must_use]
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

impl Proved {
    /*
     * Made only by the check over an image (verify_measured), from that
     * image: the measurement is its digest, so the start maps nothing else
     * under this verdict. Here and not in proved.rs, which an extraction
     * crate mounts alone.
     */
    pub(in crate::security) fn of(image: &MeasuredImage<'_>, authority: Authority) -> Self {
        Self { measurement: image.digest, authority }
    }
}

/*
 * Taken once per spawn, before any root is tried, so a capsule that falls
 * through to the enrolled roots is not hashed again for each of them. An
 * image is megabytes and a spawn from a system call runs with interrupts
 * masked, so the digest is taken a serve unit at a time, answering TLB
 * shootdowns in between. The pieces are fed to one hasher in order, so the
 * digest is exactly `blake3::hash(elf)`.
 */
fn measure(elf: &[u8]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    crate::smp::in_serve_units(elf, |piece| {
        hasher.update(piece);
    });
    *hasher.finalize().as_bytes()
}
