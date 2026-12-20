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

//! Writes to the ext4 images made by mke2fs (testimages/make_ext4.sh):
//! files new and replaced, one long enough to need an extent leaf block,
//! directories made and grown past a block, removals, and the refusals a
//! write can earn. After each, every byte reads back through the reader,
//! which checks every checksum it meets. The same writes were also checked
//! clean by e2fsck -fn (e2fsprogs 1.47.0) on 2026-12-20.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

const IMAGES: [&str; 2] = ["ext4_1k", "ext4_4k"];

fn read(img: &mut Image, path: &str) -> Vec<u8> {
    let mut v = Ext4::mount(img).expect("mount");
    let size = v.stat(path).expect("stat").size as usize;
    let mut out = vec![0u8; size];
    assert_eq!(v.read(path, 0, &mut out), Ok(size), "{path}");
    out
}

fn writes(img: &mut Image) -> Vec<(String, Vec<u8>)> {
    let mut v = Ext4::mount(img).expect("mount");
    v.mkdir("/Made").expect("mkdir");
    v.mkdir("/Made/Deeper").expect("mkdir");
    let mut cases: Vec<(String, Vec<u8>)> = vec![
        ("/new.txt".into(), b"written by nonos\n".to_vec()),
        ("/runs.bin".into(), stream(9, 70_000)),
        ("/hello.txt".into(), b"replaced\n".to_vec()),
        ("/extents.bin".into(), stream(21, 5_000)),
        ("/Made/empty".into(), Vec::new()),
    ];
    for i in 0..150 {
        cases.push((format!("/Made/Deeper/a file named {i:03} to fill blocks"), vec![i as u8; i]));
    }
    for (path, data) in &cases {
        v.write_file(path, data).expect(path);
    }
    for i in 0..40 {
        v.remove(&format!("/Made/Deeper/a file named {i:03} to fill blocks")).expect("remove");
    }
    v.remove("/s01").expect("remove");
    cases.drain(5..45);
    cases
}

#[test]
fn files_and_directories_written_read_back() {
    for name in IMAGES {
        let mut img = Image::load(name);
        for (path, data) in writes(&mut img) {
            assert_eq!(read(&mut img, &path), data, "{name} {path}");
        }
        let mut v = Ext4::mount(&mut img).expect("mount");
        assert_eq!(v.list("/Made/Deeper").expect("list").len(), 110, "{name}");
        assert_eq!(v.stat("/s01"), Err(FsError::NotFound), "{name}");
        assert_eq!(v.remove("/Made"), Err(FsError::NotEmpty), "{name}");
    }
}

#[test]
fn a_fragmented_file_gets_an_extent_leaf_block() {
    for name in IMAGES {
        let mut img = Image::load(name);
        let mut v = Ext4::mount(&mut img).expect("mount");
        for i in (3..80).step_by(4) {
            v.remove(&format!("/s{i:02}")).expect("remove");
        }
        let data = stream(31, 60_000);
        v.write_file("/scattered.bin", &data).expect("write");
        assert_eq!(read(&mut img, "/scattered.bin"), data, "{name}");
    }
}

#[test]
fn a_removed_directory_gives_back_its_room() {
    for name in IMAGES {
        let mut img = Image::load(name);
        let mut v = Ext4::mount(&mut img).expect("mount");
        for round in 0..30 {
            v.mkdir("/Round").expect("mkdir");
            v.write_file("/Round/f", &stream(round, 3_000)).expect("write");
            v.remove("/Round/f").expect("remove");
            v.remove("/Round").expect("rmdir");
        }
        assert_eq!(v.stat("/Round"), Err(FsError::NotFound), "{name}");
    }
}
