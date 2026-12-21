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

//! The ext4 images changed where a reader could be misled: a feature it
//! does not follow, an extent node, the depth of the tree, a directory
//! record. Each is refused by name.

#[path = "common/ext4_raw.rs"]
mod ext4_raw;
#[path = "common/sparse.rs"]
mod sparse;

use ext4_raw::{first_child, inode_at, reseal_superblock, u32_at};
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;

#[test]
fn a_feature_the_reader_does_not_follow_refuses_the_volume() {
    for (byte, bit, what) in [
        (97, 0x80, "an ext4 volume with inline data"),
        (98, 0x01, "an encrypted ext4 volume"),
        (96, 0x10, "an ext4 volume with meta_bg groups"),
    ] {
        let mut img = Image::load("ext4_4k");
        img.bytes[1024 + byte] |= bit;
        reseal_superblock(&mut img);
        assert_eq!(Ext4::mount(img).err(), Some(FsError::Refused(what)));
    }
}

#[test]
fn a_broken_extent_node_or_depth_is_refused() {
    for name in ["ext4_1k", "ext4_4k"] {
        let bb = Ext4::mount(Image::load(name)).expect("mount").geometry().block_bytes as usize;
        let inode = inode_at(name, "/extents.bin");
        let mut img = Image::load(name);
        let leaf = first_child(&img, inode, bb);
        img.bytes[leaf] ^= 0xFF;
        let r = Ext4::mount(img).expect("mount").read("/extents.bin", 0, &mut [0u8; 64]);
        assert_eq!(r, Err(FsError::Corrupt("extent node header")), "{name}");
        let mut img = Image::load(name);
        img.bytes[leaf + 6] = 1;
        let r = Ext4::mount(img).expect("mount").read("/extents.bin", 0, &mut [0u8; 64]);
        assert_eq!(r, Err(FsError::Corrupt("extent tree depth")), "{name}");
    }
}

#[test]
fn a_directory_record_that_overruns_its_block_is_refused() {
    let name = "ext4_4k";
    let bb = 4096;
    let inode = inode_at(name, "/many");
    let mut img = Image::load(name);
    // A small directory: its one extent lies in the inode, block at 52.
    let block = u32_at(&img.bytes, inode + 60) as usize * bb;
    img.bytes[block + 4..block + 6].copy_from_slice(&5000u16.to_le_bytes());
    let mut v = Ext4::mount(img).expect("mount");
    assert_eq!(v.list("/many"), Err(FsError::Corrupt("directory record")));
}
