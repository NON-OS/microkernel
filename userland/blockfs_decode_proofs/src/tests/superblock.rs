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

//! The superblock decoder: it gives back what the encoder wrote, and refuses
//! a block that is short, altered, or carries another magic or version.

use super::bytes::{reseal, Bytes};
use crate::check;
use crate::fs::blockfs::constants::{SUPERBLOCK_BYTES, VERSION};
use crate::fs::blockfs::deserialize::deserialize;
use crate::fs::blockfs::serialize::serialize;
use crate::fs::blockfs::{BlockFsError, BlockFsMount, BlockFsSuperblock};
use crate::fs::cryptoblock::PLAIN_BLOCK_BYTES;

const DIGEST_AT: usize = 72;

fn sample() -> BlockFsSuperblock {
    BlockFsSuperblock {
        generation: 7,
        sectors: 1 << 20,
        root_lba: 300,
        free_lba: 301,
        block_bytes: PLAIN_BLOCK_BYTES as u64,
        uuid: *b"0123456789abcdef",
        digest: [0; 32],
    }
}

#[test]
fn a_written_superblock_reads_back_with_its_digest() {
    let buf = serialize(&sample());
    let got = deserialize(&buf).expect("the encoder's own block");
    assert_eq!(got, BlockFsSuperblock { digest: got.digest, ..sample() });
    assert_eq!(got.digest[..], buf[DIGEST_AT..SUPERBLOCK_BYTES]);
    let mount = BlockFsMount { header_lba: 0, superblock: got };
    assert_eq!(mount.superblock.root_lba, sample().root_lba);
}

#[test]
fn every_short_block_is_refused() {
    let buf = serialize(&sample());
    for len in 0..SUPERBLOCK_BYTES {
        assert_eq!(deserialize(&buf[..len]), Err(BlockFsError::InvalidSuperblock), "{len}");
    }
}

#[test]
fn every_changed_byte_the_digest_covers_is_refused() {
    let good = serialize(&sample());
    for at in 0..SUPERBLOCK_BYTES {
        let mut buf = good;
        buf[at] ^= 0x01;
        assert_eq!(deserialize(&buf), Err(BlockFsError::InvalidSuperblock), "byte {at}");
    }
}

#[test]
fn bytes_past_the_superblock_are_not_read() {
    let good = serialize(&sample());
    let mut buf = good;
    buf[SUPERBLOCK_BYTES..].iter_mut().for_each(|b| *b ^= 0xFF);
    assert_eq!(deserialize(&buf), deserialize(&good));
}

#[test]
fn another_magic_or_version_is_refused_with_a_matching_digest() {
    let mut magic = serialize(&sample());
    magic[0] = b'X';
    reseal(&mut magic, DIGEST_AT);
    assert_eq!(deserialize(&magic), Err(BlockFsError::InvalidSuperblock));
    let mut version = serialize(&sample());
    version[8..16].copy_from_slice(&(VERSION + 1).to_le_bytes());
    reseal(&mut version, DIGEST_AT);
    assert_eq!(deserialize(&version), Err(BlockFsError::InvalidSuperblock));
}

#[test]
fn random_bytes_of_any_length_are_refused_without_a_panic() {
    let mut src = Bytes::new(0x5B1F_0001);
    let mut buf = [0u8; 2 * PLAIN_BLOCK_BYTES];
    for _ in 0..20_000 {
        let len = (src.next() as usize) % buf.len();
        src.fill(&mut buf[..len]);
        assert_eq!(deserialize(&buf[..len]), Err(BlockFsError::InvalidSuperblock));
    }
}

#[test]
fn a_decoded_record_is_the_one_its_encoder_writes() {
    assert!(check::superblock(&serialize(&sample())));
    let mut src = Bytes::new(0x5B1F_0003);
    let mut buf = [0u8; PLAIN_BLOCK_BYTES];
    for _ in 0..2_000 {
        src.fill(&mut buf);
        assert!(!check::superblock(&buf));
    }
}
