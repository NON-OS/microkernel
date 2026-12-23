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

//! The node decoder: it gives back what the encoder wrote, and refuses a
//! node that is short, altered, or carries another magic or version.

use super::bytes::{reseal, Bytes};
use crate::check;
use crate::fs::blockfs::constants::{NODE_BYTES, NODE_DIGEST_OFFSET, VERSION};
use crate::fs::blockfs::deserialize_node::deserialize_node;
use crate::fs::blockfs::serialize_node::serialize_node;
use crate::fs::blockfs::{BlockFsError, BlockFsNode};
use crate::fs::cryptoblock::PLAIN_BLOCK_BYTES;

fn sample() -> BlockFsNode {
    BlockFsNode {
        generation: 3,
        mode: 0x81A4,
        uid: 1000,
        gid: 1000,
        links: 1,
        size: 4096,
        blocks: 9,
        ctime: 1_766_000_000,
        mtime: 1_766_000_001,
        atime: 1_766_000_002,
        first_record_lba: 512,
        digest: [0; 32],
    }
}

#[test]
fn a_written_node_reads_back_with_its_digest() {
    let buf = serialize_node(&sample());
    let got = deserialize_node(&buf).expect("the encoder's own node");
    assert_eq!(got, BlockFsNode { digest: got.digest, ..sample() });
    assert_eq!(got.digest[..], buf[NODE_DIGEST_OFFSET..NODE_BYTES]);
}

#[test]
fn every_short_node_is_refused() {
    let buf = serialize_node(&sample());
    for len in 0..NODE_BYTES {
        assert_eq!(deserialize_node(&buf[..len]), Err(BlockFsError::InvalidSuperblock), "{len}");
    }
}

#[test]
fn every_changed_byte_the_digest_covers_is_refused() {
    let good = serialize_node(&sample());
    for at in 0..NODE_BYTES {
        let mut buf = good;
        buf[at] ^= 0x01;
        assert_eq!(deserialize_node(&buf), Err(BlockFsError::InvalidSuperblock), "byte {at}");
    }
}

#[test]
fn bytes_past_the_node_are_not_read() {
    let good = serialize_node(&sample());
    let mut buf = good;
    buf[NODE_BYTES..].iter_mut().for_each(|b| *b ^= 0xFF);
    assert_eq!(deserialize_node(&buf), deserialize_node(&good));
}

#[test]
fn another_magic_or_version_is_refused_with_a_matching_digest() {
    let mut magic = serialize_node(&sample());
    magic[0] = b'X';
    reseal(&mut magic, NODE_DIGEST_OFFSET);
    assert_eq!(deserialize_node(&magic), Err(BlockFsError::InvalidSuperblock));
    let mut version = serialize_node(&sample());
    version[8..16].copy_from_slice(&(VERSION + 1).to_le_bytes());
    reseal(&mut version, NODE_DIGEST_OFFSET);
    assert_eq!(deserialize_node(&version), Err(BlockFsError::InvalidSuperblock));
}

#[test]
fn random_bytes_of_any_length_are_refused_without_a_panic() {
    let mut src = Bytes::new(0x5B1F_0002);
    let mut buf = [0u8; 2 * PLAIN_BLOCK_BYTES];
    for _ in 0..20_000 {
        let len = (src.next() as usize) % buf.len();
        src.fill(&mut buf[..len]);
        assert_eq!(deserialize_node(&buf[..len]), Err(BlockFsError::InvalidSuperblock));
    }
}

#[test]
fn a_decoded_record_is_the_one_its_encoder_writes() {
    assert!(check::node(&serialize_node(&sample())));
    let mut src = Bytes::new(0x5B1F_0003);
    let mut buf = [0u8; PLAIN_BLOCK_BYTES];
    for _ in 0..2_000 {
        src.fill(&mut buf);
        assert!(!check::node(&buf));
    }
}

#[test]
fn bytes_no_field_holds_are_refused_unless_zero() {
    for at in [26, 27, 88, 89, 90, 91, 92, 93, 94, 95] {
        let mut buf = serialize_node(&sample());
        buf[at] = 0x01;
        reseal(&mut buf, NODE_DIGEST_OFFSET);
        assert_eq!(deserialize_node(&buf), Err(BlockFsError::InvalidSuperblock), "byte {at}");
    }
    let mut src = Bytes::new(0x5B1F_0004);
    let mut body = [0u8; NODE_DIGEST_OFFSET - 16];
    for _ in 0..2_000 {
        src.fill(&mut body);
        if src.next() & 1 == 0 {
            body[10..12].fill(0);
            body[72..].fill(0);
        }
        check::sealed_node(&body);
    }
}
