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

//! The metadata checksums of ext4 at work: each change here leaves a
//! structure the reader would take as sound, and only its checksum says it
//! was changed. A volume that keeps no checksums is read without them.

#[path = "common/ext4_raw.rs"]
mod ext4_raw;
#[path = "common/sparse.rs"]
mod sparse;

use ext4_raw::{first_child, inode_at, reseal_superblock, u32_at};
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

#[test]
fn a_changed_superblock_or_group_descriptor_is_refused() {
    let mut img = Image::load("ext4_4k");
    img.bytes[1024 + 0x78] ^= 1;
    assert_eq!(Ext4::mount(img).err(), Some(bad("ext4 superblock checksum")));
    let g = Ext4::mount(Image::load("ext4_4k")).expect("mount").geometry();
    let mut img = Image::load("ext4_4k");
    img.bytes[g.desc_block as usize * 4096 + 0x0C] ^= 1;
    let r = Ext4::mount(img).expect("mount").stat("/hello.txt");
    assert_eq!(r.err(), Some(bad("ext4 group descriptor checksum")));
}

#[test]
fn a_changed_inode_name_or_extent_is_refused() {
    for name in ["ext4_1k", "ext4_4k"] {
        let bb = Ext4::mount(Image::load(name)).expect("mount").geometry().block_bytes as usize;
        let mut img = Image::load(name);
        img.bytes[inode_at(name, "/hello.txt") + 4] ^= 1;
        let r = Ext4::mount(img).expect("mount").read("/hello.txt", 0, &mut [0u8; 8]);
        assert_eq!(r, Err(bad("ext4 inode checksum")), "{name}");
        let mut img = Image::load(name);
        let root = u32_at(&img.bytes, inode_at(name, "/") + 60) as usize * bb;
        let at =
            img.bytes[root..root + bb].windows(9).position(|w| w == b"hello.txt").expect("name");
        img.bytes[root + at] = b'j';
        let r = Ext4::mount(img).expect("mount").list("/");
        assert_eq!(r.err(), Some(bad("ext4 directory checksum")), "{name}");
        let mut img = Image::load(name);
        let leaf = first_child(&img, inode_at(name, "/extents.bin"), bb);
        img.bytes[leaf + 12 + 8] ^= 1;
        let r = Ext4::mount(img).expect("mount").read("/extents.bin", 0, &mut [0u8; 8]);
        assert_eq!(r, Err(bad("ext4 extent block checksum")), "{name}");
    }
}

#[test]
fn a_volume_that_keeps_no_checksums_is_read_without_them() {
    let mut img = Image::load("ext4_4k");
    img.bytes[1024 + 101] &= !0x04;
    reseal_superblock(&mut img);
    let mut v = Ext4::mount(img).expect("mount");
    assert_eq!(v.geometry().csum, None);
    let mut out = vec![0u8; 24];
    assert_eq!(v.read("/hello.txt", 0, &mut out), Ok(24));
}
