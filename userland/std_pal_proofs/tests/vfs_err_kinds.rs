// NONOS Operating System (AGPL-3.0-or-later)
//! Each refusal of the file service is the `io::Error` carrying its errno as
//! the raw OS error, so its kind is the one the unix std decodes that errno
//! to and a program tells a refused link from a missing name as it would on
//! Linux; EUCLEAN reads as EIO, and a status that is no errno as Other.

#![feature(io_error_more)]

use std::io::ErrorKind;

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/err.rs"]
mod err;

mod io {
    pub use std::io::Error;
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
        let e = err::vfs_err(errno);
        assert_eq!((e.kind(), e.raw_os_error()), (kind, Some(-errno)), "errno {errno}");
    }
}

#[test]
fn an_errno_with_no_kind_keeps_its_number() {
    for errno in [-5, -9, -19, -90] {
        assert_eq!(err::vfs_err(errno).raw_os_error(), Some(-errno), "errno {errno}");
    }
    assert_eq!(err::vfs_err(-117).raw_os_error(), Some(5), "EUCLEAN is EIO");
}

#[test]
fn a_status_that_is_no_errno_is_other() {
    assert_eq!(err::err("local").kind(), ErrorKind::Other);
    for status in [0, 7, -4096, i32::MIN] {
        let e = err::vfs_err(status);
        assert_eq!((e.kind(), e.raw_os_error()), (ErrorKind::Other, None), "status {status}");
    }
}
