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

//! Tables built as firmware writes them: a header of the revision given,
//! the body, and the length and sum sealed over the whole.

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

/// A structure: its type, an 8-bit length, then the rest.
pub fn structure(kind: u8, rest: &[u8]) -> Vec<u8> {
    [vec![kind, (rest.len() + 2) as u8], rest.to_vec()].concat()
}

/// A DBG2 device of `port` with one memory register and the path given.
pub fn device(port: u16, path: &[u8]) -> Vec<u8> {
    let len = 22 + 16 + path.len();
    let mut d = [vec![0], le(len as u64, 2), vec![1], le(path.len() as u64, 2)].concat();
    d.extend([le(38, 2), le(0, 4), le(u64::from(port), 2), le(3, 2), le(0, 2)].concat());
    d.extend([le(22, 2), le(34, 2), vec![0, 32, 0, 3], le(0x0900_0000, 8), le(0x1000, 4)].concat());
    [d, path.to_vec()].concat()
}

/// A GTDT of `rev` with no platform timers, or with one watchdog.
pub fn gtdt(rev: u8, watchdog: bool) -> Vec<u8> {
    let fixed = if rev >= 3 { 104 } else { 96 };
    let mut b = [le(0x2A43_0000, 8), le(0, 4)].concat();
    for gsiv in [29, 30, 27, 26] {
        b.extend([le(gsiv, 4), le(2, 4)].concat());
    }
    b.extend(
        [le(0x2A80_0000, 8), le(u64::from(watchdog), 4), le(fixed * u64::from(watchdog), 4)]
            .concat(),
    );
    if rev >= 3 {
        b.extend([le(28, 4), le(4, 4)].concat());
    }
    if watchdog {
        b.extend([vec![1], le(28, 2), vec![0], le(0x2A44_0000, 8), le(0x2A45_0000, 8)].concat());
        b.extend([le(93, 4), le(0, 4)].concat());
    }
    table(b"GTDT", rev, &b)
}

/// A GICC of 82 bytes for processor `uid`.
pub fn gicc(uid: u32) -> Vec<u8> {
    let mut r = [vec![0, 0], le(u64::from(uid), 4), le(u64::from(uid), 4), le(1, 4)].concat();
    r.extend([le(0, 4), le(23, 4), vec![0; 32], le(25, 4), vec![0; 8]].concat());
    r.extend([le(u64::from(uid) << 8, 8), vec![1, 0], le(21, 2), le(22, 2)].concat());
    structure(0x0B, &r)
}

pub fn madt(structures: &[Vec<u8>]) -> Vec<u8> {
    table(b"APIC", 6, &[le(0, 8), structures.concat()].concat())
}

pub fn node(flags: u32, parent: u32, resources: &[u32]) -> Vec<u8> {
    let r: Vec<u8> = resources.iter().flat_map(|x| le(u64::from(*x), 4)).collect();
    let rest = [vec![0, 0], le(u64::from(flags), 4), le(u64::from(parent), 4), le(0, 4)];
    structure(0, &[rest.concat(), le(resources.len() as u64, 4), r].concat())
}

pub fn cache(next: u32) -> Vec<u8> {
    let rest = [vec![0, 0], le(0xFF, 4), le(u64::from(next), 4), le(1 << 16, 4), le(64, 4)];
    structure(1, &[rest.concat(), vec![4, 0xA], le(64, 2), le(1, 4)].concat())
}
