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

//! The drive BLAKE3 digests, each in a context of its own, so a chunk
//! digest can never stand for a group or those of the table.

use crate::layout::DIGEST_BYTES;

pub type Digest = [u8; DIGEST_BYTES];

const CHUNK: &str = "NONOS package drive 2026-12 chunk";
const GROUP: &str = "NONOS package drive 2026-12 digest group";
const GROUPS: &str = "NONOS package drive 2026-12 group list";
const TABLE: &str = "NONOS package drive 2026-12 entry table";

fn derive(context: &str, bytes: &[u8]) -> Digest {
    let mut h = blake3::Hasher::new_derive_key(context);
    h.update(bytes);
    *h.finalize().as_bytes()
}

/// The digest of a chunk: its bytes, the last chunk as short as it is.
pub fn chunk(bytes: &[u8]) -> Digest {
    derive(CHUNK, bytes)
}

/// The digest of a group: its chunk digests, in order.
pub fn group(digests: &[u8]) -> Digest {
    derive(GROUP, digests)
}

/// The digest of the group list: every group digest, in order.
pub fn groups(list: &[u8]) -> Digest {
    derive(GROUPS, list)
}

/// The digest of the entry table: the whole table, records and pool.
pub fn table(bytes: &[u8]) -> Digest {
    derive(TABLE, bytes)
}
