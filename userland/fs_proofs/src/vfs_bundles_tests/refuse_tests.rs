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

//! What /toolchains refuses: every write form, EROFS at the gate and no
//! write through a handle; a path no bundle can hold; a name the kernel
//! does not list; a chunk the kernel refused, EIO for the rest of the vfs
//! life, with every bundle that names it as a part.

use nonos_libc::toolchain::{refuse_toolchain, toolchain_reads};

use super::fixture::{bytes, file, go_bundle, open_read, part, shelved, store_over, OWNER};
use crate::protocol::{EBADF, EIO, ENAMETOOLONG, ENOENT, EROFS};
use crate::store::{Lock, OpenMode, StoreError};
use crate::vfs_util::map_store_err;

#[test]
fn every_open_that_would_write_is_erofs_and_a_handle_writes_nothing() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let path = "/toolchains/go/bin/go";
    for mode in [
        OpenMode::new(true, false, false, false, false),
        OpenMode::new(false, false, true, false, false),
        OpenMode::new(false, false, false, true, false),
        OpenMode::new(false, false, false, false, false).demanding(),
        OpenMode::WRITE,
        OpenMode::CREATE_NEW,
    ] {
        let refused = s.open(path, OWNER, mode).err();
        assert_eq!(refused.map(map_store_err), Some(EROFS), "{mode:?}");
    }
    let fd = open_read(&mut s, path).expect("open");
    assert_eq!(s.write(fd, OWNER, b"over").err().map(map_store_err), Some(EBADF));
    assert_eq!(s.write_at(fd, OWNER, 0, b"over").err().map(map_store_err), Some(EBADF));
    assert_eq!(s.lock(fd, OWNER, Lock::Exclusive).err().map(map_store_err), Some(EBADF));
    assert_eq!(s.read(fd, OWNER, 64).unwrap(), b"\x7fELF go", "the bytes are as shipped");
}

#[test]
fn a_path_no_bundle_can_hold_is_refused_before_any_read() {
    let s = store_over(vec![go_bundle(&bytes(10))]);
    let asked = toolchain_reads();
    let long_name = format!("/toolchains/{}", "a".repeat(33));
    let long_path = format!("/toolchains/go/{}", ["b"; 129].join("/"));
    let long_part = format!("/toolchains/go/{}", "c".repeat(256));
    for (path, want) in [
        ("/toolchains/go/../go/bin/go", StoreError::Inval),
        ("/toolchains/../etc", StoreError::Inval),
        ("/toolchains/go/./bin", StoreError::Inval),
        ("/toolchains/go//bin", StoreError::Inval),
        ("/toolchains/go/bin/go\0", StoreError::Inval),
        ("/toolchains/g\0o", StoreError::Inval),
        ("//toolchains/go", StoreError::Inval),
        (long_name.as_str(), StoreError::NameTooLong),
        (long_path.as_str(), StoreError::NameTooLong),
        (long_part.as_str(), StoreError::NameTooLong),
        ("/toolchains/Go", StoreError::NotFound),
        ("/toolchains/go/bin/gö", StoreError::NotFound),
    ] {
        assert_eq!(s.stat(path).err(), Some(want), "{path:?}");
    }
    assert_eq!(map_store_err(StoreError::NameTooLong), ENAMETOOLONG);
    assert_eq!(toolchain_reads(), asked, "refused at the edge, nothing mounted");
    assert!(crate::normalize("/toolchains/go/../x").is_none(), "and before it, by the handlers");
}

#[test]
fn a_toolchain_not_listed_is_enoent() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    assert_eq!(s.stat("/toolchains/rust").err().map(map_store_err), Some(ENOENT));
    assert_eq!(open_read(&mut s, "/toolchains/rust/bin/rustc").err(), Some(StoreError::NotFound));
    assert_eq!(s.stat("/toolchains/go/bin/gofmt").err(), Some(StoreError::NotFound));
    let mut none = store_over(Vec::new());
    assert_eq!(none.stat("/toolchains").err(), Some(StoreError::NotFound), "no partition");
    assert_eq!(open_read(&mut none, "/toolchains/go/bin/go").err(), Some(StoreError::NotFound));
}

#[test]
fn a_chunk_that_fails_its_hash_is_eio_from_then_on() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fd = open_read(&mut s, "/toolchains/go/bin/go").expect("open");
    let fmt = open_read(&mut s, "/toolchains/go/src/fmt.go").expect("open");
    refuse_toolchain(0);
    assert_eq!(s.read(fd, OWNER, 4).err().map(map_store_err), Some(EIO));
    assert_eq!(s.read(fmt, OWNER, 4).err(), Some(StoreError::Io), "every handle on it");
    assert_eq!(s.stat("/toolchains/go/bin").err(), Some(StoreError::Io), "the bundle is refused");
    assert_eq!(open_read(&mut s, "/toolchains/go/bin/go").err(), Some(StoreError::Io));
    assert!(s.children("/toolchains/go", 4096, 1, None, false).is_empty());
}

#[test]
fn a_bundle_refused_at_its_mount_is_eio_and_the_others_serve() {
    let lua = shelved("lua", &[file("lua", b"elf")]);
    let mut s = store_over(vec![go_bundle(&bytes(10)), lua]);
    refuse_toolchain(0);
    assert_eq!(s.stat("/toolchains/go/bin/go").err(), Some(StoreError::Io));
    let fd = open_read(&mut s, "/toolchains/lua/lua").expect("lua still served");
    assert_eq!(s.read(fd, OWNER, 8).unwrap(), b"elf");
}

#[test]
fn a_part_refused_after_the_mount_refuses_the_bundle_naming_it() {
    let llvm = shelved("llvm", &[file("clang", b"clang")]);
    let rust = shelved("rust", &[part("llvm", llvm.root), file("rustc", b"rustc")]);
    let mut s = store_over(vec![rust, llvm]);
    let own = open_read(&mut s, "/toolchains/rust/rustc").expect("open");
    let clang = open_read(&mut s, "/toolchains/rust/clang").expect("open");
    refuse_toolchain(1);
    assert_eq!(s.read(clang, OWNER, 8).err(), Some(StoreError::Io));
    assert_eq!(s.read(own, OWNER, 8).err(), Some(StoreError::Io), "not served without its part");
    assert_eq!(s.stat("/toolchains/rust").err(), Some(StoreError::Io));
}
