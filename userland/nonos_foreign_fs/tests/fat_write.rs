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

//! Writes to the FAT12, FAT16 and FAT32 images made by mkfs.vfat: new and
//! replaced files, directories made and grown, removals, and the refusals a
//! write can earn. After each, every byte reads back and the volume checks
//! clean (common/fat_check.rs). The same writes were also checked by
//! fsck.fat 4.2 and read by mtools 4.0.43 on 2026-12-20.

#[path = "common/fat_check.rs"]
mod fat_check;
#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use fat_check::check;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

const IMAGES: [&str; 3] = ["fat12", "fat16", "fat32"];

fn read(img: &mut Image, path: &str) -> Vec<u8> {
    let mut fat = Fat::mount(img).expect("mount");
    let size = fat.stat(path).expect("stat").size as usize;
    let mut out = vec![0u8; size];
    assert_eq!(fat.read(path, 0, &mut out), Ok(size));
    out
}

#[test]
fn files_written_new_and_replaced_read_back_and_check_clean() {
    for name in IMAGES {
        let mut img = Image::load(name);
        let cases: [(&str, Vec<u8>); 5] = [
            ("/new.txt", b"written by nonos\n".to_vec()),
            ("/A much longer name, with commas.bin", stream(9, 70_000)),
            ("/hello.txt", b"replaced\n".to_vec()),
            ("/Dir/Sub/deep.bin", stream(11, 3)),
            ("/empty again.txt", Vec::new()),
        ];
        for (path, data) in &cases {
            Fat::mount(&mut img).expect("mount").write_file(path, data).expect(path);
        }
        for (path, data) in &cases {
            assert_eq!(&read(&mut img, path), data, "{name} {path}");
        }
        assert_eq!(check(&mut img, false), 0, "{name}: clusters left unnamed");
        let hello = Fat::mount(&mut img).expect("mount").stat("/hello.txt").expect("stat");
        assert_eq!(hello.name, "hello.txt", "{name}: a replace keeps the name as it was");
    }
}

#[test]
fn directories_are_made_grown_and_removed() {
    for name in IMAGES {
        let mut img = Image::load(name);
        let mut fat = Fat::mount(&mut img).expect("mount");
        fat.mkdir("/Made").expect("mkdir");
        fat.mkdir("/Made/Deeper").expect("mkdir");
        for i in 0..120 {
            fat.write_file(&format!("/Made/Deeper/a file named {i:03}.txt"), &[i as u8])
                .expect("write");
        }
        assert_eq!(
            fat.list("/Made/Deeper").expect("list").len(),
            120,
            "{name}: grown past one cluster"
        );
        assert_eq!(fat.remove("/Made"), Err(FsError::NotEmpty));
        for i in 0..120 {
            fat.remove(&format!("/Made/Deeper/a file named {i:03}.txt")).expect("remove");
        }
        fat.remove("/Made/Deeper").expect("rmdir");
        fat.remove("/frag.bin").expect("remove");
        assert_eq!(fat.stat("/frag.bin"), Err(FsError::NotFound));
        assert_eq!(check(&mut img, false), 0, "{name}");
    }
}

#[test]
fn a_write_that_cannot_be_held_is_refused_by_name() {
    let mut img = Image::load("fat12");
    let mut fat = Fat::mount(&mut img).expect("mount");
    for bad in ["/a:b", "/star*", "/dot.", "/space ", "/.", "/tab\there"] {
        assert_eq!(fat.write_file(bad, b"x"), Err(FsError::BadName), "{bad:?}");
    }
    assert_eq!(fat.mkdir("/Dir"), Err(FsError::Exists));
    assert_eq!(fat.write_file("/Dir", b"x"), Err(FsError::IsDir));
    assert_eq!(fat.write_file("/hello.txt/x", b"x"), Err(FsError::NotDir));
    assert_eq!(fat.write_file("/nowhere/x", b"x"), Err(FsError::NotFound));
    assert_eq!(fat.write_file("/huge.bin", &vec![7u8; 9 << 20]), Err(FsError::NoSpace));
    assert_eq!(fat.read("/huge.bin", 0, &mut [0u8; 1]), Err(FsError::NotFound));
    assert_eq!(check(&mut img, false), 0, "a refused write leaves nothing behind");
}

#[test]
fn a_fixed_root_that_is_full_refuses_one_more_name() {
    let mut img = Image::load("fat16");
    let mut fat = Fat::mount(&mut img).expect("mount");
    let mut n = 0;
    let last = loop {
        match fat.write_file(&format!("/r{n}"), b"") {
            Ok(()) => n += 1,
            Err(e) => break e,
        }
    };
    assert_eq!(last, FsError::NoSpace);
    assert!(n > 100, "only {n} names before the root was full");
}
