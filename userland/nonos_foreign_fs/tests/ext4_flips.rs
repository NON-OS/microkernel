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

//! Bytes flipped at random over the sectors of the ext4 images that hold
//! anything past the superblock: every answer is an answer, and most
//! damaged volumes still mount, so the reads behind the mount are reached.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::ext4::Ext4;
use sparse::Image;

#[test]
fn bytes_flipped_at_random_never_panic() {
    let mut x: u64 = 0xA076_1D64_78BD_642F;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let paths =
        ["/", "/many", "/big", "/Dir/Sub", "/extents.bin", "/hello.txt", "/Dir/Sub/deep.bin"];
    for name in ["ext4_1k", "ext4_4k"] {
        let mut img = Image::load(name);
        // Only sectors that hold something: the superblock, descriptors,
        // inode tables, directories and extent nodes are all among them.
        let held: Vec<usize> = (0..img.bytes.len() / 512)
            .filter(|&s| s > 3 && img.bytes[s * 512..][..512].iter().any(|&b| b != 0))
            .collect();
        let (mut mounted, mut answered) = (0, 0);
        for _ in 0..1000 {
            let mut undo = Vec::new();
            for _ in 0..1 + rnd(8) {
                // Past the superblock, whose own checksum refuses any change
                // to it (tests/ext4_csum.rs), so the reads behind it are reached.
                let at = held[rnd(held.len())] * 512 + rnd(512);
                undo.push((at, img.bytes[at]));
                img.bytes[at] = rnd(256) as u8;
            }
            if let Ok(mut v) = Ext4::mount(&mut img) {
                mounted += 1;
                for p in paths {
                    answered += v.list(p).is_ok() as u32;
                    answered += v.read(p, 0, &mut [0u8; 4096]).is_ok() as u32;
                }
            }
            for (at, was) in undo.into_iter().rev() {
                img.bytes[at] = was;
            }
        }
        // The damage must leave most volumes mountable, or it tests little.
        assert!(mounted > 500 && answered > 1000, "{name}: {mounted} mounted, {answered} answered");
    }
}
