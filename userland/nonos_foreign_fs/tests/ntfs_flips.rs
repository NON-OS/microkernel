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

//! Bytes flipped at random over the sectors of the NTFS image that hold
//! anything but the 0xFF of its log: every answer is an answer, and most
//! damaged volumes still mount, so the reads behind the mount are reached.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::ntfs::Ntfs;
use sparse::Image;

#[test]
fn bytes_flipped_at_random_never_panic() {
    let mut x: u64 = 0xE703_7ED1_A0B4_28DB;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut img = Image::load("ntfs");
    let held: Vec<usize> = (0..img.bytes.len() / 512)
        .filter(|s| img.bytes[s * 512..][..512].iter().any(|&b| b != 0 && b != 0xFF))
        .collect();
    let paths = ["/", "/many", "/Dir/Sub", "/frag.bin", "/hello.txt", "/Dir/Sub/deep.bin"];
    let (mut mounted, mut answered) = (0, 0);
    for _ in 0..2000 {
        let mut undo = Vec::new();
        for _ in 0..1 + rnd(8) {
            let at = held[rnd(held.len())] * 512 + rnd(512);
            undo.push((at, img.bytes[at]));
            img.bytes[at] = rnd(256) as u8;
        }
        if let Ok(mut v) = Ntfs::mount(&mut img) {
            mounted += 1;
            for p in paths {
                answered +=
                    v.list(p).is_ok() as u32 + v.read(p, 0, &mut [0u8; 4096]).is_ok() as u32;
            }
        }
        for (at, was) in undo.into_iter().rev() {
            img.bytes[at] = was;
        }
    }
    assert!(mounted > 1000 && answered > 2000, "{mounted} mounted, {answered} answered");
}
