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

//! What the fuzz targets and the tests ask of each decoder: any bytes either
//! decode or are refused, without a panic, and a record that decodes is the
//! one its encoder writes back byte for byte. A decoder that took two
//! encodings of one record would let a change to the disk go unseen.

use crate::crypto::hash::blake3_hash;
use crate::fs::blockfs::constants::{
    NODE_BYTES, NODE_DIGEST_OFFSET, NODE_MAGIC, SUPERBLOCK_BYTES, VERSION,
};
use crate::fs::blockfs::deserialize::deserialize;
use crate::fs::blockfs::deserialize_node::deserialize_node;
use crate::fs::blockfs::serialize::serialize;
use crate::fs::blockfs::serialize_node::serialize_node;

/// Whether `data` decodes as a superblock; panics if it decodes to one the
/// encoder writes differently.
pub fn superblock(data: &[u8]) -> bool {
    let Ok(sb) = deserialize(data) else { return false };
    assert_eq!(serialize(&sb)[..SUPERBLOCK_BYTES], data[..SUPERBLOCK_BYTES]);
    true
}

/// Whether `data` decodes as a node; panics if it decodes to one the encoder
/// writes differently.
pub fn node(data: &[u8]) -> bool {
    let Ok(n) = deserialize_node(data) else { return false };
    assert_eq!(serialize_node(&n)[..NODE_BYTES], data[..NODE_BYTES]);
    true
}

/// `data` as the body of a node with the node magic and version and a digest
/// that matches it, so every field byte reaches the decoder past its digest;
/// panics if the node decodes to one the encoder writes differently.
pub fn sealed_node(data: &[u8]) -> bool {
    let mut buf = [0u8; NODE_BYTES];
    let body = &mut buf[16..NODE_DIGEST_OFFSET];
    let n = data.len().min(body.len());
    body[..n].copy_from_slice(&data[..n]);
    buf[0..8].copy_from_slice(&NODE_MAGIC);
    buf[8..16].copy_from_slice(&VERSION.to_le_bytes());
    let d = blake3_hash(&buf[..NODE_DIGEST_OFFSET]);
    buf[NODE_DIGEST_OFFSET..].copy_from_slice(&d);
    node(&buf)
}
