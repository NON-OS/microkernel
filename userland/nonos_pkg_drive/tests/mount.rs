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

//! A drive mounted under /pkg as the vfs mounts it: stat, open, read, seek
//! and close by handle, each handle its opener alone; links followed
//! inside the drive and refused out of it; and the listing the vfs sends.

mod common;

use common::{dir, file};
use nonos_pkg_drive::mount::{Mount, MountError, Whence, PER_OWNER};
use nonos_pkg_drive::pack::Item;
use nonos_pkg_drive::testing::{Anchor, Mem};
use nonos_pkg_drive::Role;

fn link(t: &str) -> Item {
    Item::Link { target: t.as_bytes().to_vec() }
}

fn device() -> (Anchor, Mem) {
    let a = Anchor::new(8);
    let items = [
        ("bin", dir()),
        ("bin/cargo", link("../lib/cargo")),
        ("bin/escape", link("../../etc/passwd")),
        ("bin/loop", link("loop")),
        ("bin/rooted", link("/lib/cargo")),
        ("bin/rustc", file(b"rustc!")),
        ("lib", dir()),
        ("lib/cargo", file(b"cargo bytes")),
        ("sysroot", link("lib")),
    ];
    let img = a.image(&items, Role::Packages, 1);
    (a, Mem::new(img))
}

#[test]
fn files_open_read_seek_and_close_by_their_openers_handle() {
    let (a, m) = device();
    let mut mt = Mount::new(m.open(&a, 1, 1 << 20).unwrap());
    let st = mt.stat("bin/rustc").unwrap();
    assert_eq!((st.size, st.is_dir), (6, false));
    assert!(mt.stat("").unwrap().is_dir && mt.stat("lib").unwrap().is_dir);
    let h = mt.open("bin/rustc", 10).unwrap();
    assert_eq!(mt.read(h, 10, 3).unwrap(), b"rus");
    assert_eq!(mt.read(h, 10, 100).unwrap(), b"tc!");
    assert_eq!(mt.read(h, 10, 100).unwrap(), b"");
    assert_eq!(mt.seek(h, 10, Whence::End, -2).unwrap(), 4);
    assert_eq!(mt.read(h, 10, 9).unwrap(), b"c!");
    assert_eq!(mt.read(h, 11, 9).err(), Some(MountError::BadHandle), "another process's handle");
    assert_eq!(mt.seek(h, 10, Whence::Set, -1).err(), Some(MountError::Invalid));
    mt.close(h, 10).unwrap();
    assert_eq!(mt.read(h, 10, 1).err(), Some(MountError::BadHandle));
    assert_eq!(mt.open("lib", 10).err(), Some(MountError::IsDir));
    assert_eq!(mt.open("nope", 10).err(), Some(MountError::NotFound));
}

#[test]
fn links_are_followed_inside_the_drive_and_refused_out_of_it() {
    let (a, m) = device();
    let mut mt = Mount::new(m.open(&a, 1, 1 << 20).unwrap());
    let h = mt.open("bin/cargo", 1).unwrap();
    assert_eq!(mt.read(h, 1, 64).unwrap(), b"cargo bytes");
    let h = mt.open("sysroot/cargo", 1).unwrap();
    assert_eq!(mt.read(h, 1, 64).unwrap(), b"cargo bytes", "a link in the middle of a path");
    for p in ["bin/escape", "bin/loop", "bin/rooted", "../lib/cargo", "bin/rustc/x"] {
        assert_eq!(mt.open(p, 1).err(), Some(MountError::NotFound), "{p}");
    }
}

#[test]
fn a_process_holds_at_most_its_share_and_ends_with_its_handles_closed() {
    let (a, m) = device();
    let mut mt = Mount::new(m.open(&a, 1, 1 << 20).unwrap());
    for _ in 0..PER_OWNER {
        mt.open("bin/rustc", 3).unwrap();
    }
    assert_eq!(mt.open("bin/rustc", 3).err(), Some(MountError::Full));
    assert!(mt.open("bin/rustc", 4).is_ok(), "another process's share");
    mt.reap(3);
    assert!(mt.open("bin/rustc", 3).is_ok());
    assert_eq!(mt.close_ended(|o| o == 3), 1, "process 4 ended; its one handle closes");
}

#[test]
fn the_listing_names_every_path_under_a_directory_with_the_mounts_root() {
    let (a, m) = device();
    let mt = Mount::new(m.open(&a, 1, 1 << 20).unwrap());
    let names = |under: &str| {
        let raw = mt.list(under, "/pkg", 4096);
        let (mut out, mut at) = (Vec::new(), 0);
        while at < raw.len() {
            let n = raw[at] as usize;
            out.push(String::from_utf8(raw[at + 1..at + 1 + n].to_vec()).unwrap());
            at += 1 + n;
        }
        out
    };
    assert_eq!(names("lib"), ["/pkg/lib/cargo"]);
    assert_eq!(names("").len(), 9);
    assert!(names("").contains(&"/pkg/bin/".to_string()));
    assert!(mt.list("", "/pkg", 20).len() <= 20, "the budget holds");
}
