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

//! The on-disk layout the decoders rely on: each record fits a plain block
//! with its digest last, nothing is allocated inside the header ring, the
//! mode type bits stay apart from the permission bits, and a sealed sector
//! names its own format.

use crate::fs::blockfs::constants::{
    FIRST_ALLOC_LBA, HEADER_RING_SECTORS, MAGIC, MODE_755, MODE_DIR, MODE_FILE, NODE_BYTES,
    NODE_DIGEST_OFFSET, NODE_MAGIC, SUPERBLOCK_BYTES,
};
use crate::fs::cryptoblock::constants::{AAD_PREFIX, NONCE_BYTES, SECTOR_BYTES, TAG_BYTES};
use crate::fs::cryptoblock::PLAIN_BLOCK_BYTES;

#[test]
fn each_record_fits_a_plain_block_with_its_digest_last() {
    assert_eq!(PLAIN_BLOCK_BYTES, SECTOR_BYTES - NONCE_BYTES - TAG_BYTES);
    const { assert!(SUPERBLOCK_BYTES <= PLAIN_BLOCK_BYTES && NODE_BYTES <= PLAIN_BLOCK_BYTES) };
    assert_eq!(NODE_DIGEST_OFFSET + 32, NODE_BYTES);
}

#[test]
fn nothing_is_allocated_inside_the_header_ring() {
    assert_eq!(FIRST_ALLOC_LBA, HEADER_RING_SECTORS);
}

#[test]
fn the_type_bits_are_apart_from_each_other_and_the_permissions() {
    assert_eq!(MODE_DIR & MODE_FILE, 0);
    assert_eq!((MODE_DIR | MODE_FILE) & MODE_755, 0);
}

#[test]
fn a_sealed_sector_names_its_own_format() {
    assert_ne!(AAD_PREFIX[..8], MAGIC);
    assert_ne!(AAD_PREFIX[..8], NODE_MAGIC);
}
