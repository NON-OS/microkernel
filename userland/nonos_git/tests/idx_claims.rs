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
//! An index is held to its own length: a fanout claiming more objects than
//! the file has room for finds nothing, and is never trusted to size a read.

use std::cell::Cell;

use nonos_git::{pack_lookup_in, write_pack_index, ObjectId, PackError, PackWindow};

/// The index's bytes, and the largest read the lookup asked of them.
struct Recording {
    bytes: Vec<u8>,
    widest: Cell<usize>,
}

impl PackWindow for Recording {
    fn window(&self, offset: u64, len: usize) -> Result<Vec<u8>, PackError> {
        self.widest.set(self.widest.get().max(len));
        self.bytes.as_slice().window(offset, len)
    }
}

fn recording(bytes: Vec<u8>) -> Recording {
    Recording { bytes, widest: Cell::new(0) }
}

fn id(first: u8, rest: u8) -> ObjectId {
    let mut b = [rest; 20];
    b[0] = first;
    ObjectId::from_bytes(b)
}

/// A header and a fanout in which every count is `count`, and nothing more.
fn bare_fanout(count: u32) -> Vec<u8> {
    let mut out = vec![0xFF, 0x74, 0x4F, 0x63];
    out.extend_from_slice(&2u32.to_be_bytes());
    for _ in 0..256 {
        out.extend_from_slice(&count.to_be_bytes());
    }
    out
}

#[test]
fn a_fanout_claiming_objects_the_file_lacks_sizes_no_read() {
    // Two hundred million objects under the first byte 0x00, in a file of
    // just its header and fanout: the bucket once asked for four gigabytes.
    let idx = recording(bare_fanout(200_000_000));
    assert_eq!(pack_lookup_in(&idx, &id(0x00, 0x11)), None);
    let len = idx.bytes.len();
    assert!(idx.widest.get() <= len, "asked for {} of a {len} byte index", idx.widest.get());
}

#[test]
fn an_index_one_byte_short_of_its_tables_finds_nothing() {
    let rows = [(id(0x10, 1), 12, 0), (id(0x20, 2), 40, 0), (id(0x20, 3), 70, 0)];
    let whole = write_pack_index(&rows, &[0xAB; 20]).expect("index");
    assert_eq!(pack_lookup_in(whole.as_slice(), &id(0x20, 3)), Some(70));
    let short = whole[..whole.len() - 1].to_vec();
    assert_eq!(pack_lookup_in(short.as_slice(), &id(0x20, 3)), None);
}

#[test]
fn every_object_of_a_whole_index_is_still_found() {
    let rows: Vec<(ObjectId, u64, u32)> =
        (0..=255u8).map(|b| (id(b, b ^ 0x5A), 12 + u64::from(b) * 30, 0)).collect();
    let whole = write_pack_index(&rows, &[0xCD; 20]).expect("index");
    let idx = recording(whole);
    for (oid, at, _) in &rows {
        assert_eq!(pack_lookup_in(&idx, oid), Some(*at));
    }
    assert!(idx.widest.get() <= 1024 + 8);
}
