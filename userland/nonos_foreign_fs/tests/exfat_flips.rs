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

//! Bytes flipped at random over the boot region, the table and the first
//! clusters of the heap of the exFAT image: every answer is an answer.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;
#[path = "common/tree.rs"]
mod tree;

use nonos_foreign_fs::exfat::ExFat;
use sparse::Image;
use tree::files;

#[test]
fn bytes_flipped_at_random_never_panic() {
    let mut x: u64 = 0xD1B5_4A32_D192_ED03;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut img = Image::load("exfat");
    let g = ExFat::mount(&mut img).expect("mount").geometry();
    let meta = (g.heap_offset + 64 * g.cluster_bytes as u64) as usize;
    let paths: Vec<String> = files().into_iter().map(|(p, _)| p).collect();
    for _ in 0..2000 {
        let mut undo = Vec::new();
        for _ in 0..1 + rnd(8) {
            // Past the checksummed boot region half the time, or it rarely mounts.
            let at = if rnd(2) == 0 {
                rnd(meta)
            } else {
                g.fat_offset as usize + rnd(meta - g.fat_offset as usize)
            };
            undo.push((at, img.bytes[at]));
            img.bytes[at] = rnd(256) as u8;
        }
        if let Ok(mut v) = ExFat::mount(&mut img) {
            let _ = v.list("/");
            let _ = v.list("/many");
            for p in &paths {
                let _ = v.read(p, 0, &mut [0u8; 4096]);
            }
        }
        for (at, was) in undo.into_iter().rev() {
            img.bytes[at] = was;
        }
    }
}
