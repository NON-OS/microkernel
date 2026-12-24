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

//! A directory open of a listing vfs refused answers the errno vfs gave
//! (file/store/list_fail.rs, over vfs errmsg), so a guest walking /toolchains sees ENOENT,
//! EIO, EAGAIN or ENOTDIR, and only a reason with no Linux name EACCES.

use super::list_fail::dir_errno;
use super::vfs_errmsg::errmsg;
use crate::linux::abi::errno;

#[test]
fn each_vfs_errno_reaches_the_guest() {
    assert_eq!(dir_errno(errmsg(-2)), errno::ENOENT);
    assert_eq!(dir_errno(errmsg(-5)), errno::EIO);
    assert_eq!(dir_errno(errmsg(-11)), errno::EAGAIN);
    assert_eq!(dir_errno(errmsg(-20)), errno::ENOTDIR);
    assert_eq!(dir_errno(errmsg(-13)), errno::EACCES);
}

#[test]
fn a_reason_without_a_linux_name_stays_eacces() {
    assert_eq!(dir_errno(errmsg(-99)), errno::EACCES);
    for local in ["vfs ipc failed", "vfs path invalid", "vfs list malformed", "operation failed"] {
        assert_eq!(dir_errno(local), errno::EACCES, "{local}");
    }
}

/// The open asks the mapping, and the store keeps the errno vfs answered.
#[test]
fn the_open_and_the_store_carry_the_errno() {
    let open = include_str!("../../../../capsule_linux/src/linux/file/dir.rs");
    assert!(open.contains("Err(why) => return errno::fail(store::dir_errno(why)),"));
    let listed = include_str!("../../../../capsule_linux/src/linux/file/store/listed.rs");
    assert!(listed.contains("vfs::ListFail::Status(status) => vfs::errmsg(status),"));
}
