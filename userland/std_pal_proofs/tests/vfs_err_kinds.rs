// NONOS Operating System (AGPL-3.0-or-later)
//! Each refusal of the file service reads as the kind the unix std decodes
//! its errno to, so a program tells a refused link from a missing name as
//! it would on Linux.

#![feature(io_error_more)]

use std::io::ErrorKind;

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/err.rs"]
mod err;

mod io {
    pub use std::io::{Error, ErrorKind};
}

// The errnos capsule_vfs/src/protocol/errno.rs names, and the kind of each.
const KINDS: [(i32, ErrorKind); 14] = [
    (-1, ErrorKind::PermissionDenied),
    (-2, ErrorKind::NotFound),
    (-11, ErrorKind::WouldBlock),
    (-13, ErrorKind::PermissionDenied),
    (-16, ErrorKind::ResourceBusy),
    (-17, ErrorKind::AlreadyExists),
    (-20, ErrorKind::NotADirectory),
    (-21, ErrorKind::IsADirectory),
    (-22, ErrorKind::InvalidInput),
    (-28, ErrorKind::StorageFull),
    (-30, ErrorKind::ReadOnlyFilesystem),
    (-36, ErrorKind::InvalidFilename),
    (-39, ErrorKind::DirectoryNotEmpty),
    (-40, ErrorKind::FilesystemLoop),
];

#[test]
fn every_link_refusal_has_its_unix_kind() {
    for (errno, kind) in KINDS {
        assert_eq!(err::vfs_err(errno).kind(), kind, "errno {errno}");
    }
}

#[test]
fn an_errno_with_no_kind_is_other() {
    assert_eq!(err::err("local").kind(), ErrorKind::Other);
    for errno in [-5, -9, -90, -117, 0, 7] {
        assert_eq!(err::vfs_err(errno).kind(), ErrorKind::Other, "errno {errno}");
    }
}
