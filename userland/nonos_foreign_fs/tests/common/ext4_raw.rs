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

//! Raw places in the ext4 test images, found as the reader finds them, and
//! the superblock sealed again after a test changed it.

use nonos_foreign_fs::ext4::Ext4;

use super::sparse::Image;

pub fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// Where the inode of `path` sits in the image, found as the reader does.
pub fn inode_at(name: &str, path: &str) -> usize {
    let mut v = Ext4::mount(Image::load(name)).expect("mount");
    let (g, ino) = (v.geometry(), v.stat(path).expect("stat").ino as usize);
    let img = Image::load(name);
    let (bb, ipg) = (g.block_bytes as usize, g.inodes_per_group as usize);
    let desc = g.desc_block as usize * bb + (ino - 1) / ipg * g.desc_bytes as usize;
    let table = u32_at(&img.bytes, desc + 8) as usize;
    table * bb + (ino - 1) % ipg * g.inode_bytes as usize
}

/// CRC32C as ext4 keeps it: the raw remainder, no final inversion.
pub fn crc32c(mut c: u32, data: &[u8]) -> u32 {
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0x82F6_3B78 } else { c >> 1 };
        }
    }
    c
}

/// The superblock sealed again after a test changed it.
pub fn reseal_superblock(img: &mut Image) {
    let sum = crc32c(!0, &img.bytes[1024..1024 + 0x3FC]);
    img.bytes[1024 + 0x3FC..1024 + 0x400].copy_from_slice(&sum.to_le_bytes());
}

/// The block the root of the extent tree of an inode points to first.
pub fn first_child(img: &Image, inode: usize, bb: usize) -> usize {
    assert_eq!(&img.bytes[inode + 40..inode + 42], &[0x0A, 0xF3]);
    assert_eq!(u32_at(&img.bytes, inode + 46) & 0xFFFF, 1, "a root of depth 1");
    u32_at(&img.bytes, inode + 56) as usize * bb
}
