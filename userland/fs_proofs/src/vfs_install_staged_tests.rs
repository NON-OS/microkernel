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

//! An install in chunks swaps the whole file in at its last chunk, and one
//! that stops part way leaves the old file
//! (`capsule_vfs/src/store/fdtable/install.rs`).

use crate::vfs_store::{Store, StoreError};

const A: u32 = 7;
const B: u32 = 8;

fn store_with(path: &str, bytes: &[u8]) -> Store {
    let mut s = Store::new();
    s.mkdir("/pkg", 0).expect("pkg");
    s.install_chunk(path, 0, bytes, A, true).expect("the old file");
    s
}

#[test]
fn readers_see_the_old_file_until_the_last_chunk() {
    let mut s = store_with("/pkg/app", b"old bytes");
    s.install_chunk("/pkg/app", 0, b"new ", A, false).expect("first chunk");
    assert_eq!(s.persistable("/pkg/app", A).expect("old"), b"old bytes");
    s.install_chunk("/pkg/app", 4, b"bytes!", A, true).expect("last chunk");
    assert_eq!(s.persistable("/pkg/app", A).expect("new"), b"new bytes!");
}

#[test]
fn an_install_that_stops_part_way_leaves_the_old_file() {
    let mut s = store_with("/pkg/app", b"old bytes");
    s.install_chunk("/pkg/app", 0, b"new ", A, false).expect("first chunk");
    assert_eq!(s.install_chunk("/pkg/app", 9, b"x", A, true), Err(StoreError::Inval));
    s.install_chunk("/pkg/app", 0, b"again", A, false).expect("started over");
    assert_eq!(s.persistable("/pkg/app", A).expect("old"), b"old bytes");
}

#[test]
fn a_later_chunk_needs_its_own_start() {
    let mut s = store_with("/pkg/app", b"old");
    assert_eq!(s.install_chunk("/pkg/app", 3, b"more", A, true), Err(StoreError::NotFound));
    s.install_chunk("/pkg/app", 0, b"new", A, false).expect("A starts");
    assert_eq!(s.install_chunk("/pkg/app", 3, b"more", B, true), Err(StoreError::NotFound));
    assert_eq!(s.persistable("/pkg/app", A).expect("old"), b"old");
}
