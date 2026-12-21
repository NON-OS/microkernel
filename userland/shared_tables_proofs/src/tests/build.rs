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

//! Tables built in memory: a header of the revision given, the body, and
//! the length and sum sealed over the whole.

use alloc::vec::Vec;

use crate::check::seal;

pub fn le(v: u64, n: usize) -> Vec<u8> {
    v.to_le_bytes()[..n].to_vec()
}

/// A table of `sig` and `rev` whose body follows its 36-byte header.
pub fn table(sig: &[u8; 4], rev: u8, body: &[u8]) -> Vec<u8> {
    let mut t = [[0u8; 36].as_slice(), body].concat();
    t[8] = rev;
    seal(sig, &t)
}

/// An SPCR of `rev`: a PL011 at 0x0900_0000 on GSIV 33 at 115200, no PCI
/// port, a clock from revision 3, a rate and the path from revision 4.
pub fn spcr(rev: u8, path: &[u8]) -> Vec<u8> {
    let mut b = [vec![0x03, 0, 0, 0, 0, 32, 0, 3], le(0x0900_0000, 8)].concat();
    b.extend([vec![8, 0], le(33, 4), vec![7, 0, 1, 0, 0, 0], le(0xFFFF, 2)].concat());
    b.extend([le(0, 2), vec![0; 3], le(0, 4), vec![0]].concat());
    b.extend(le(if rev >= 3 { 24_000_000 } else { 0 }, 4));
    if rev >= 4 {
        b.extend([le(1_500_000, 4), le(path.len() as u64, 2), le(88, 2), path.to_vec()].concat());
    }
    table(b"SPCR", rev, &b)
}

/// A subspace of `kind` that is `len` bytes, its length byte set.
pub fn subspace(kind: u8, len: u8) -> Vec<u8> {
    let mut s = vec![0u8; usize::from(len)];
    s[0] = kind;
    s[1] = len;
    s
}

/// A PCCT of `flags` and the subspaces given, in order.
pub fn pcct(flags: u32, subspaces: &[Vec<u8>]) -> Vec<u8> {
    table(b"PCCT", 1, &[le(u64::from(flags), 4), vec![0; 8], subspaces.concat()].concat())
}
