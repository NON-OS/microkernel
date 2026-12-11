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

//! /pkg through the vfs store, as the capsule serves it
//! (capsule_vfs/src/pkg): stat, open, read, seek and close under /pkg; the
//! listing of /pkg, and /pkg/ in a listing of /; no drive, no /pkg, tried
//! again a second later; without the drive right (a release image vfs),
//! no /pkg and the rest of the store served; a chunk changed after the
//! mount refused, never served.

use nonos_libc::drive::{flip_drive_byte, set_drive, set_drive_right, set_time_ms};
use nonos_pkg_drive::pack::{Item, Source};
use nonos_pkg_drive::{testing::Anchor, Role};

use crate::pkg::FD_BASE;
use crate::store::{SeekWhence, Store, StoreError};

fn file(b: &[u8]) -> Item {
    Item::File { source: Source::Bytes(b.to_vec()), mode: 0o755, sha256: None }
}

fn image() -> Vec<u8> {
    let big: Vec<u8> = (0..200_000).map(|i| (i % 251) as u8).collect();
    let items = [
        ("bin", Item::Dir { mode: 0o755 }),
        ("bin/rustc", file(b"\x7fELF rustc")),
        ("lib", Item::Dir { mode: 0o755 }),
        ("lib/librustc_driver.so", file(&big)),
    ];
    Anchor::new(3).image(&items, Role::Packages, 1)
}

fn names(raw: &[u8]) -> Vec<String> {
    let (mut out, mut at) = (Vec::new(), 0);
    while at < raw.len() {
        let n = raw[at] as usize;
        out.push(String::from_utf8(raw[at + 1..at + 1 + n].to_vec()).unwrap());
        at += 1 + n;
    }
    out
}

#[test]
fn a_file_under_pkg_opens_reads_seeks_and_closes() {
    set_drive(Some(image()));
    let mut s = Store::new();
    assert_eq!(s.stat("/pkg/bin/rustc").unwrap(), (10, false, 0, 0o555));
    assert!(s.stat("/pkg").unwrap().1, "/pkg is a directory");
    let fd = s.open("/pkg/bin/rustc", 7, false, false, false, false, false).unwrap();
    assert!(fd >= FD_BASE);
    assert_eq!(s.read(fd, 7, 4).unwrap(), b"\x7fELF");
    assert_eq!(s.seek(fd, 7, SeekWhence::Set, 5).unwrap(), 5);
    assert_eq!(s.read(fd, 7, 64).unwrap(), b"rustc");
    assert_eq!(s.read(fd, 8, 1).err(), Some(StoreError::BadFd), "another process");
    s.close(fd, 7).unwrap();
    assert_eq!(s.read(fd, 7, 1).err(), Some(StoreError::BadFd));
    assert_eq!(s.open("/pkg/nope", 7, false, false, false, false, false).err(), Some(StoreError::NotFound));
    assert!(crate::vfs_path::is_read_only("/pkg/bin/rustc"), "the handlers refuse writes under /pkg");
}

#[test]
fn pkg_lists_its_paths_and_shows_in_its_parent() {
    set_drive(Some(image()));
    let s = Store::new();
    assert_eq!(names(&s.list("/pkg/lib", 4096, 1)), ["/pkg/lib/librustc_driver.so"]);
    assert_eq!(names(&s.list("/pkg", 4096, 1)).len(), 4);
    assert!(names(&s.list("/", 4096, 1)).contains(&"/pkg/".to_string()));
}

#[test]
fn with_no_drive_pkg_is_absent_and_is_tried_again_a_second_later() {
    set_drive(None);
    set_time_ms(1_000_000);
    let s = Store::new();
    assert_eq!(s.stat("/pkg/bin/rustc").err(), Some(StoreError::NotFound));
    assert!(!names(&s.list("/", 4096, 1)).contains(&"/pkg/".to_string()));
    set_drive(Some(image()));
    set_time_ms(1_000_500);
    assert_eq!(s.stat("/pkg/bin/rustc").err(), Some(StoreError::NotFound), "not yet tried again");
    set_time_ms(1_001_000);
    assert!(s.stat("/pkg/bin/rustc").is_ok(), "attached on the next try");
}

#[test]
fn without_the_drive_right_pkg_is_absent_and_the_store_serves() {
    set_drive(Some(image()));
    set_drive_right(false);
    set_time_ms(2_000_000);
    let mut s = Store::new();
    assert_eq!(s.stat("/pkg/bin/rustc").err(), Some(StoreError::NotFound));
    assert_eq!(s.stat("/pkg").err(), Some(StoreError::NotFound));
    let fd = s.open("/f", 7, true, true, false, false, true).unwrap();
    s.write(fd, 7, b"kept").unwrap();
    s.seek(fd, 7, SeekWhence::Set, 0).unwrap();
    assert_eq!(s.read(fd, 7, 16).unwrap(), b"kept", "the rest of the store serves");
    let root = names(&s.list("/", 4096, 1));
    assert!(root.contains(&"/f".to_string()) && !root.contains(&"/pkg/".to_string()), "{root:?}");
}

#[test]
fn a_chunk_changed_on_the_drive_after_the_mount_is_refused() {
    let img = image();
    let h = nonos_pkg_drive::Header::parse(&img[..4096]).unwrap();
    set_drive(Some(img));
    let mut s = Store::new();
    let fd = s.open("/pkg/lib/librustc_driver.so", 2, false, false, false, false, false).unwrap();
    flip_drive_byte((h.data_off + 100_000) as usize, 0x10);
    assert_eq!(s.seek(fd, 2, SeekWhence::Set, 99_000).unwrap(), 99_000);
    assert_eq!(s.read(fd, 2, 4096).err(), Some(StoreError::Inval));
    assert_eq!(s.seek(fd, 2, SeekWhence::Set, 0).unwrap(), 0);
    assert_eq!(s.read(fd, 2, 3).unwrap(), [0, 1, 2], "the untouched first chunk still reads");
}
