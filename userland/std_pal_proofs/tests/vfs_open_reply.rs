// NONOS Operating System (AGPL-3.0-or-later)
//! File opens install a local descriptor only after receiving one VFS handle.

use std::{io, os, path, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/file/open.rs"]
mod open;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/open_options.rs"]
pub mod open_options;
#[path = "vfs_open/support.rs"]
mod sys;

struct File {
    port: u32,
    fd: u32,
    path: Vec<u8>,
    desc: sys::fd::FileDesc,
}

#[test]
fn accepts_handle_zero() -> io::Result<()> {
    let file = File::open(path::Path::new("zero"), &open_options::OpenOptions::new())?;
    assert_eq!(
        (file.port, file.fd, file.path.as_slice(), file.desc.0),
        (7, 0, b"zero".as_slice(), 5)
    );
    assert_eq!(sys::fd::take_installed(), Some(0));
    Ok(())
}

#[test]
fn refuses_missing_or_short_handles() {
    check_refusal("missing");
    check_refusal("short");
}

#[test]
fn refuses_a_handle_with_trailing_bytes() {
    check_refusal("extra");
}

fn check_refusal(path: &str) {
    let result = File::open(path::Path::new(path), &open_options::OpenOptions::new());
    let error = result.err().expect("malformed handle refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(sys::fd::take_installed(), None);
}
