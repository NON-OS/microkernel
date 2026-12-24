// NONOS Operating System (AGPL-3.0-or-later)
//! Existence checks over the file service distinguish absence from refusal.

extern crate alloc;

use std::{io, path};
#[path = "vfs_stat/server.rs"]
mod server;
use server::{protocol, store};

#[path = "../../../toolchain/nonos-std/sys/pal/nonos/errno.rs"]
pub mod errno;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/root_dir.rs"]
mod root_dir;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/stat.rs"]
mod stat;

#[path = "vfs_stat/sys.rs"]
mod sys;

#[test]
fn distinguishes_present_and_absent_paths() -> io::Result<()> {
    use sys::fs::nonos::attr::FileAttr;

    assert!(stat::exists(path::Path::new("present"))?);
    assert!(!stat::exists(path::Path::new("absent"))?);
    let FileAttr(size, dir, times, writable, link) = stat::lstat(path::Path::new("present"))?;
    assert_eq!((size, dir, times, writable, link), (5, true, [10, 20, 30], true, false));
    Ok(())
}

#[test]
fn lstat_reports_the_link_and_stat_its_target() -> io::Result<()> {
    use sys::fs::nonos::attr::FileAttr;

    let FileAttr(size, dir, times, writable, link) = stat::lstat(path::Path::new("l"))?;
    assert_eq!((size, dir, writable, link), (7, false, false, true));
    assert_eq!(times, [41, 42, 43], "modified, accessed, born, each from its own word");
    let FileAttr(size, dir, _, _, link) = stat::stat(path::Path::new("l"))?;
    assert_eq!((size, dir, link), (5, true, false));
    Ok(())
}

#[test]
fn reports_access_refusal() {
    check_error("denied", io::ErrorKind::PermissionDenied);
}

#[test]
fn reports_transport_failure() {
    check_error("timed-out", io::ErrorKind::TimedOut);
}

#[test]
fn reports_incomplete_metadata() {
    check_error("truncated", io::ErrorKind::Other);
    check_error("metadata-prefix", io::ErrorKind::Other);
    check_error("one-byte-short", io::ErrorKind::Other);
}

#[test]
fn rejects_metadata_with_trailing_bytes() {
    check_error("one-byte-extra", io::ErrorKind::Other);
}

fn check_error(path: &str, expected: io::ErrorKind) {
    let error = stat::exists(path::Path::new(path)).unwrap_err();
    assert_eq!(error.kind(), expected);
}

#[test]
fn with_no_root_a_refusal_stays_a_refusal() {
    use sys::fs::nonos::transport::file_root;

    let denied = stat::exists(path::Path::new("denied")).expect_err("refused");
    assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied);
    let asked = Err(io::Error::from(io::ErrorKind::PermissionDenied));
    let made = root_dir::made(path::Path::new("/tmp"), asked, file_root).expect_err("refused");
    assert_eq!(made.kind(), io::ErrorKind::PermissionDenied);
}
