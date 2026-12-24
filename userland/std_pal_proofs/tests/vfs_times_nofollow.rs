// NONOS Operating System (AGPL-3.0-or-later)
//! set_times follows a link to its target; set_times_nofollow asks the file
//! service not to, which sets the times of a link there itself, as Linux
//! does, and an error the service answers comes back as it is.

#![feature(io_error_more)]

use std::cell::RefCell;
use std::io::{self, ErrorKind};
use std::path::{self, Path};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/err.rs"]
pub mod err;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/meta.rs"]
pub mod meta;

thread_local!(static SENT: RefCell<Vec<(u16, u16, Vec<u8>)>> = const { RefCell::new(Vec::new()) });

#[path = "vfs_times_nofollow/sys.rs"]
pub mod sys;

fn sent() -> Vec<(u16, u16, Vec<u8>)> {
    SENT.with(|s| s.borrow().clone())
}

fn times() -> sys::fs::nonos::times::FileTimes {
    sys::fs::nonos::times::FileTimes([5, 6])
}

#[test]
fn set_times_follows_and_nofollow_asks_not_to() -> io::Result<()> {
    meta::set_times(Path::new("/tmp/f"), times())?;
    meta::set_times_nofollow(Path::new("/tmp/f"), times())?;
    let mut body = b"/tmp/f".to_vec();
    body.extend_from_slice(&5u64.to_le_bytes());
    body.extend_from_slice(&6u64.to_le_bytes());
    assert_eq!(sent(), [(27, 0, body.clone()), (27, 1, body)]);
    Ok(())
}

#[test]
fn nofollow_at_a_link_sets_the_link_and_a_refusal_comes_back() {
    assert!(meta::set_times(Path::new("/tmp/l"), times()).is_ok());
    assert!(meta::set_times_nofollow(Path::new("/tmp/l"), times()).is_ok());
    let error = meta::set_times_nofollow(Path::new("/tmp/theirs"), times()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}
