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
//! The two varints in a pack object header, at the edge of 64 bits. Each
//! overflowed with a shift past bit 63 until fuzzing found it; a hostile
//! server could send one and the terminal, built with panic = abort, ended.

use nonos_git::{build_index_rows, read_pack, PackError, Sha1};

/// A pack holding one object whose header is `entry`, trailer made to match.
fn pack_with(entry: &[u8]) -> Vec<u8> {
    let mut out = b"PACK\0\0\0\x02\0\0\0\x01".to_vec();
    out.extend_from_slice(entry);
    let sha = Sha1::digest(&out);
    out.extend_from_slice(&sha);
    out
}

#[test]
fn a_size_past_64_bits_is_refused_not_a_panic() {
    // Type blob (3), four size bits, then continuation bytes for ever.
    let mut entry = vec![0xB0];
    entry.extend(std::iter::repeat_n(0xFF, 12));
    entry.push(0x01);
    assert_eq!(read_pack(&pack_with(&entry)).err(), Some(PackError::Overflow));
    assert_eq!(build_index_rows(&pack_with(&entry)).err(), Some(PackError::Overflow));
}

#[test]
fn a_size_that_fits_64_bits_exactly_is_read_as_a_size() {
    // 4 + 7 * 8 = 60 bits, then a chunk of 0x0F fills bits 60..63.
    let mut entry = vec![0xBF];
    entry.extend(std::iter::repeat_n(0xFF, 8));
    entry.push(0x0F);
    // The size is u64::MAX: refused as more than any object, not as overflow.
    let got = read_pack(&pack_with(&entry)).err();
    assert!(got.is_some() && got != Some(PackError::Overflow), "{got:?}");
    // One bit more than fits.
    let last = entry.len() - 1;
    entry[last] = 0x1F;
    assert_eq!(read_pack(&pack_with(&entry)).err(), Some(PackError::Overflow));
}

#[test]
fn an_ofs_delta_offset_past_64_bits_is_refused_not_a_panic() {
    // Type ofs-delta (6), size 1, then an offset that never ends.
    let mut entry = vec![0x61];
    entry.extend(std::iter::repeat_n(0xFF, 10));
    entry.push(0x01);
    assert_eq!(read_pack(&pack_with(&entry)).err(), Some(PackError::Overflow));
}

#[test]
fn the_input_fuzzing_found_is_refused() {
    let body = include_bytes!("data/fuzz_pack_varint_overflow.bin");
    let mut pack = body.to_vec();
    pack.extend_from_slice(&Sha1::digest(body));
    assert!(read_pack(&pack).is_err());
    assert!(build_index_rows(&pack).is_err());
}

/// A pack whose header claims `count` objects over `body`, trailer made to match.
fn claiming(count: u32, body: &[u8]) -> Vec<u8> {
    let mut out = b"PACK\0\0\0\x02".to_vec();
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(body);
    let sha = Sha1::digest(&out);
    out.extend_from_slice(&sha);
    out
}

#[test]
fn a_count_the_bytes_cannot_hold_is_refused_before_anything_is_reserved() {
    // Four billion objects claimed over twenty bytes: refused, not reserved.
    assert_eq!(read_pack(&claiming(u32::MAX, &[0u8; 20])).err(), Some(PackError::Truncated));
    assert_eq!(build_index_rows(&claiming(u32::MAX, &[0u8; 20])).err(), Some(PackError::Truncated));
    // At the edge: twenty bytes hold at most ten two-byte entries.
    assert_eq!(read_pack(&claiming(11, &[0u8; 20])).err(), Some(PackError::Truncated));
    // Ten passes the header and is refused at the first entry instead: a
    // zero byte names object type 0, which the format does not define.
    assert_eq!(read_pack(&claiming(10, &[0u8; 20])).err(), Some(PackError::ObjectType(0)));
}
