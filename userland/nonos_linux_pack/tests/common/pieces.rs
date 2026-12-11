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

//! The pieces both piece test files build: a whole of 5.5 pages cut after
//! page 3 into two version 3 packs.

use super::common::{src, vimish};
use nonos_linux_pack::{build, Kind, Piece, Source, PAGE};

/// A whole of 5.5 pages, cut after page 3: two pieces.
pub fn whole() -> Vec<u8> {
    (0..PAGE * 11 / 2).map(|i| (i / PAGE * 17 + i % 253) as u8).collect()
}

pub fn piece(number: u16, at: usize, w: &[u8]) -> Piece {
    let mut id = [0u8; 16];
    id.copy_from_slice(&blake3::hash(w).as_bytes()[..16]);
    Piece { number, count: 2, at: at as u64, whole: w.len() as u64, id }
}

pub fn pieced<'a>(name: &str, bytes: &'a [u8], p: Piece) -> Vec<Source<'a>> {
    let mut s = vimish();
    s.push(Source { piece: Some(p), ..src(name, Kind::File, false, bytes) });
    s
}

pub fn packs(w: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let cut = 3 * PAGE;
    let a = build(pieced("usr/lib/libhuge.so", &w[..cut], piece(0, 0, w))).unwrap();
    let b = build(pieced("usr/lib/libhuge.so", &w[cut..], piece(1, cut, w))).unwrap();
    (a, b)
}
