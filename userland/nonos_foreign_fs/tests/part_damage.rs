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

//! A partition table is untrusted too: bytes flipped at random over the
//! MBR, both GPT headers and both entry arrays must come back as a table or
//! an error, and every extent a table gives must lie on the drive.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::part::{partitions, Window};
use sparse::Image;

#[test]
fn bytes_flipped_at_random_never_panic_nor_reach_off_the_drive() {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut drives = [Image::load("mbr_fat32"), Image::load("gpt_fat16_fat12")];
    for round in 0..4000 {
        let img = &mut drives[round % 2];
        let len = img.bytes.len();
        // LBA 0 to 33 and the last 33 sectors: every byte a table reads.
        let span = [(0, 34 * 512), (len - 33 * 512, len)];
        let mut undo = Vec::new();
        for _ in 0..1 + rnd(6) {
            let (lo, hi) = span[rnd(2)];
            let at = lo + rnd(hi - lo);
            undo.push((at, img.bytes[at]));
            img.bytes[at] = rnd(256) as u8;
        }
        let sectors = (len / 512) as u64;
        if let Ok(parts) = partitions(&mut *img) {
            for p in parts {
                assert!(p.first + p.sectors <= sectors, "round {round}: {p:?}");
                assert!(Window::new(&mut *img, p.first, p.sectors).is_ok());
            }
        }
        for (at, was) in undo.into_iter().rev() {
            img.bytes[at] = was;
        }
    }
}
