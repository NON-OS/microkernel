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

//! A drive past one group of chunk digests: 2049 chunks, so the last chunk
//! digest lies in a second, one-digest group, read and checked on its own.

mod common;

use common::{file, image, open};
use nonos_pkg_drive::layout::{CHUNK_BYTES, GROUP_CHUNKS};

#[test]
fn the_chunk_past_a_full_group_is_checked_in_the_next() {
    let n = (GROUP_CHUNKS * CHUNK_BYTES + 100) as usize;
    let bytes: Vec<u8> = (0..n).map(|i| (i % 253) as u8).collect();
    let d = open(image(&[("big", file(&bytes))])).unwrap();
    assert_eq!((d.h.chunks(), d.h.groups), (GROUP_CHUNKS + 1, 2));
    assert_eq!(d.groups.span(1).unwrap(), (CHUNK_BYTES, 32));
    assert!(d.groups.span(2).is_err());
    assert_eq!(d.read(&d.table.find(b"big").unwrap()).unwrap(), bytes);
}
