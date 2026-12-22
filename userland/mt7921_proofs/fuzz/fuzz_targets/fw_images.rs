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

//! Any bytes as the MT7921 ROM patch and RAM code files, through the
//! driver's own `fw` mounted by mt7921_proofs, often laid out as the
//! files are: a patch header counting its section records, and a RAM
//! trailer counting the region records before it. Nothing panics. Every
//! patch section is of the information type, not empty, and inside the
//! file; the RAM regions run back to back from the file's start and end
//! before their records, at most MAX_REGIONS of them.

#![no_main]

use libfuzzer_sys::fuzz_target;
use mt7921_proofs::fw::patch::{sections, MAX_SECTIONS};
use mt7921_proofs::fw::ram::{regions, MAX_REGIONS};

/// A patch: the 96-octet header counting `n` records at 44, the records
/// of the information type, each at an offset and of a length from `b`,
/// then `b` as the body.
fn patch(n: u8, b: &[u8]) -> Vec<u8> {
    let n = usize::from(n % 10);
    let mut f = vec![0u8; 96 + 64 * n];
    f[44..48].copy_from_slice(&(n as u32).to_be_bytes());
    for i in 0..n {
        let (at, x) = (96 + 64 * i, b.get(i).copied().unwrap_or(0));
        let kind = if x & 0x80 == 0 { 2u32 } else { u32::from(x) };
        f[at..at + 4].copy_from_slice(&kind.to_be_bytes());
        let offs = f.len() as u32 + u32::from(x & 0x1f);
        f[at + 4..at + 8].copy_from_slice(&offs.to_be_bytes());
        f[at + 16..at + 20].copy_from_slice(&u32::from(x & 0x3f).to_be_bytes());
    }
    f.extend_from_slice(b);
    f
}

/// RAM code: `b` as the regions' bytes, `n` records of lengths from `b`,
/// then the trailer counting them.
fn ram(n: u8, b: &[u8]) -> Vec<u8> {
    let n = usize::from(n % 18);
    let mut f = b.to_vec();
    for i in 0..n {
        let mut r = [0u8; 40];
        let len = b.get(i).map_or(0, |x| u32::from(x & 0x1f));
        r[20..24].copy_from_slice(&len.to_le_bytes());
        f.extend_from_slice(&r);
    }
    let mut t = [0u8; 36];
    t[2] = n as u8;
    f.extend_from_slice(&t);
    f
}

fuzz_target!(|data: &[u8]| {
    let Some((&[how, n], rest)) = data.split_first_chunk::<2>() else { return };
    let img = match how % 3 {
        0 => rest.to_vec(),
        1 => patch(n, rest),
        _ => ram(n, rest),
    };

    if let Some(s) = sections(&img) {
        assert!((1..=MAX_SECTIONS).contains(&s.len()));
        for (i, x) in s.iter().enumerate() {
            let at = 96 + 64 * i;
            assert_eq!(u32::from_be_bytes(img[at..at + 4].try_into().unwrap()) & 0xffff, 2);
            assert!(x.len > 0 && x.offs + x.len <= img.len(), "a section past the file");
        }
    }

    if let Some(r) = regions(&img) {
        assert!((1..=MAX_REGIONS).contains(&r.len()));
        let table = img.len() - 36 - 40 * r.len();
        let mut next = 0;
        for x in &r {
            assert_eq!(x.offs, next, "regions not back to back from the start");
            next = x.offs + x.len;
        }
        assert!(next <= table, "a region into its own records");
    }
});
