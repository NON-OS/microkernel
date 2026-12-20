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

//! Where the exFAT writer puts a new entry set: inside one sector whenever
//! the set fits in one, so a cut cannot leave half a set behind. Every set
//! the writes made is found by scanning the image for File entries whose
//! set checksum holds and whose name is one the test wrote.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::exfat::ExFat;
use sparse::Image;

/// The exFAT set checksum: every byte of the set but the checksum itself.
fn sum(set: &[u8]) -> u16 {
    let mut s: u16 = 0;
    for (i, &b) in set.iter().enumerate() {
        if i != 2 && i != 3 {
            s = s.rotate_right(1).wrapping_add(b as u16);
        }
    }
    s
}

/// The (offset, slots) of every sound set whose name starts with `tag`.
fn sets(img: &Image, tag: &str) -> Vec<(usize, usize)> {
    let tag: Vec<u8> = tag.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let b = &img.bytes;
    let mut out = Vec::new();
    for at in (0..b.len() - 64).step_by(32) {
        let n = b[at + 1] as usize + 1;
        if b[at] != 0x85 || n < 3 || at + n * 32 > b.len() {
            continue;
        }
        let set = &b[at..at + n * 32];
        let named = set[64] == 0xC1 && set[66..].starts_with(&tag);
        if named && u16::from_le_bytes([set[2], set[3]]) == sum(set) {
            out.push((at, n));
        }
    }
    out
}

#[test]
fn a_new_set_that_fits_a_sector_is_kept_inside_one() {
    let mut img = Image::load("exfat");
    let mut v = ExFat::mount(&mut img).expect("mount");
    v.mkdir("/Packed").expect("mkdir");
    for n in 0..150usize {
        let name = format!("/Packed/packed {n} {}", "x".repeat((n * 7) % 200));
        v.write_file(&name, &[n as u8]).expect("write");
        if n % 5 == 0 {
            v.remove(&name).expect("remove");
        }
    }
    let found = sets(&img, "packed ");
    assert_eq!(found.len(), 120, "every live set is found");
    for (at, n) in found {
        let crosses = at / 512 != (at + n * 32 - 1) / 512;
        assert!(n > 16 || !crosses, "a set of {n} slots at {at:#x} crosses a sector");
    }
}
