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

//! The reader tests' drive: a tree with a five-chunk library and a small
//! file, signed by the throwaway anchor of crate::testing.

pub use nonos_pkg_drive::testing::{Anchor, Mem};
use nonos_pkg_drive::layout::CHUNK_BYTES;
use nonos_pkg_drive::reader::Drive;
use nonos_pkg_drive::{Error, Role};

use super::{dir, file};

pub fn anchor() -> Anchor {
    Anchor::new(5)
}

pub fn big() -> Vec<u8> {
    (0..5 * CHUNK_BYTES as usize + 321).map(|i| (i * 13 % 247) as u8).collect()
}

pub fn device(a: &Anchor) -> Mem {
    let items = [("lib", dir()), ("lib/librustc_driver.so", file(&big())), ("rustc", file(b"rustc"))];
    let img = a.image(&items, Role::Packages, 1);
    assert_eq!(img.len() % 4096, 0, "the image ends on a whole 4096 bytes");
    Mem::new(img)
}

pub fn open<'m>(m: &'m Mem, a: &Anchor, floor: u64, cache: usize) -> Result<Drive<&'m Mem>, Error> {
    m.open(a, floor, cache)
}
