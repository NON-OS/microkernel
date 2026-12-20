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

//! Writes to the exFAT image made by mkfs.exfat: new and replaced files,
//! directories made and grown, removals, and the refusals a write can earn.
//! After each, every byte reads back and the volume checks clean
//! (common/exfat_check.rs). The same writes were also checked by fsck.exfat
//! (exfatprogs 1.2.2) and read through exfat-fuse 1.4 on 2026-12-20.

#[path = "common/exfat_check.rs"]
mod exfat_check;
#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use exfat_check::check;
use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

const IMAGES: [&str; 1] = ["exfat"];

fn read(img: &mut Image, path: &str) -> Vec<u8> {
    let mut fat = ExFat::mount(img).expect("mount");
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
            ("/A much longer name, with commas and past fifteen units.bin", stream(9, 70_000)),
            ("/hello.txt", b"replaced\n".to_vec()),
            ("/Dir/Sub/deep.bin", stream(11, 3)),
            ("/empty again.txt", Vec::new()),
        ];
        for (path, data) in &cases {
            ExFat::mount(&mut img).expect("mount").write_file(path, data).expect(path);
        }
        for (path, data) in &cases {
            assert_eq!(&read(&mut img, path), data, "{name} {path}");
        }
        assert_eq!(check(&mut img), 0, "{name}: clusters left unnamed");
        let hello = ExFat::mount(&mut img).expect("mount").stat("/hello.txt").expect("stat");
        assert_eq!(hello.name, "hello.txt", "{name}: a replace keeps the name as it was");
    }
}

#[test]
fn directories_are_made_grown_and_removed() {
    for name in IMAGES {
        let mut img = Image::load(name);
        let mut fat = ExFat::mount(&mut img).expect("mount");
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
        assert_eq!(check(&mut img), 0, "{name}");
    }
}

#[test]
fn a_write_that_cannot_be_held_is_refused_by_name() {
    let mut img = Image::load("exfat");
    let mut fat = ExFat::mount(&mut img).expect("mount");
    for bad in ["/a:b", "/star*", "/.", "/tab\there", "/q?"] {
        assert_eq!(fat.write_file(bad, b"x"), Err(FsError::BadName), "{bad:?}");
    }
    assert_eq!(fat.mkdir("/Dir"), Err(FsError::Exists));
    assert_eq!(fat.write_file("/Dir", b"x"), Err(FsError::IsDir));
    assert_eq!(fat.write_file("/hello.txt/x", b"x"), Err(FsError::NotDir));
    assert_eq!(fat.write_file("/nowhere/x", b"x"), Err(FsError::NotFound));
    assert_eq!(fat.write_file("/huge.bin", &vec![7u8; 30 << 20]), Err(FsError::NoSpace));
    assert_eq!(fat.read("/huge.bin", 0, &mut [0u8; 1]), Err(FsError::NotFound));
    assert_eq!(check(&mut img), 0, "a refused write leaves nothing behind");
}

#[test]
fn the_root_grows_past_its_first_cluster() {
    let mut img = Image::load("exfat");
    let mut fat = ExFat::mount(&mut img).expect("mount");
    for n in 0..200 {
        fat.write_file(&format!("/top name {n}"), b"r").expect("write");
    }
    assert!(fat.list("/").expect("list").len() > 200);
    assert_eq!(check(&mut img), 0);
}
