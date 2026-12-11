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

//! The drive fixed sizes and the byte places of the header.

/// "NONOSPKD": a NONOS package drive.
pub const MAGIC: [u8; 8] = *b"NONOSPKD";
pub const VERSION: u32 = 1;

/// The header length, and the alignment of every region after it.
pub const HEADER_BYTES: usize = 4096;
pub const ALIGN: u64 = 4096;

/// A chunk, the unit every read is checked in.
pub const CHUNK_BYTES: u64 = 64 * 1024;
pub const DIGEST_BYTES: usize = 32;
/// Chunk digests in a group: the worth of one chunk.
pub const GROUP_CHUNKS: u64 = CHUNK_BYTES / DIGEST_BYTES as u64;

/// The signed part of the header: bytes 0..SIGNED_BYTES.
pub const SIGNED_BYTES: usize = 256;
/// The domain of the signed part: these bytes, NUL-padded to 16, at DOMAIN_AT,
/// so a signature over the header of a drive is never one over anything else.
pub const DOMAIN: [u8; 16] = *b"nonos.pkg-drive\0";
pub const DOMAIN_AT: usize = 184;
/// The serial of the image, a u64 a reader holds a floor for.
pub const SERIAL_AT: usize = 200;
/// The ed25519 signature over the signed part.
pub const ED25519_AT: usize = 256;
pub const ED25519_BYTES: usize = 64;
/// The ML-DSA-65 signature over the signed part.
pub const MLDSA65_AT: usize = ED25519_AT + ED25519_BYTES;
pub const MLDSA65_BYTES: usize = 3309;

/// The entry table record and its header (count, pool offset).
pub const RECORD_BYTES: usize = 72;
pub const TABLE_HEAD_BYTES: usize = 8;
/// A path or link target longest, as the PATH_MAX of Linux.
pub const PATH_MAX: usize = 4096;

/// The label: a name for people, at most this many bytes, NUL-padded.
pub const LABEL_BYTES: usize = 32;

/// `n` rounded up to `to`, or None past u64.
pub fn round_up(n: u64, to: u64) -> Option<u64> {
    n.checked_add(to - 1).map(|v| v / to * to)
}

/// Chunks the data region holds, the last one short or whole.
pub fn chunks(data_bytes: u64) -> u64 {
    data_bytes.div_ceil(CHUNK_BYTES)
}

/// Groups of chunk digests for that many chunks.
pub fn groups(chunks: u64) -> u64 {
    chunks.div_ceil(GROUP_CHUNKS)
}
