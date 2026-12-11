// NONOS Operating System (AGPL-3.0-or-later)
//! Existence checks over the file service distinguish absence from refusal.

extern crate alloc;

use std::{io, path};
#[path = "vfs_stat/server.rs"]
mod server;
use server::{protocol, store};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/stat.rs"]
mod stat;

mod sys {
    pub mod fs {
        pub mod nonos {
            pub mod attr {
                pub struct FileAttr(pub u64, pub bool, pub [u64; 3], pub bool);

                impl FileAttr {
                    pub fn new(size: u64, dir: bool, times: [u64; 3], writable: bool) -> Self {
                        Self(size, dir, times, writable)
                    }
                }
            }

            pub mod transport {
                use std::{io, path::Path};

                pub const BODY_OFF: usize = 24;
                pub const OP_STAT: u16 = 5;

                pub fn getpid() -> u32 {
                    31
                }

                pub fn vfs_port() -> io::Result<u32> {
                    Ok(7)
                }

                pub fn path_body(_pid: u32, path: &Path) -> io::Result<Vec<u8>> {
                    Ok(path.as_os_str().as_encoded_bytes().to_vec())
                }

                pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
                    assert_eq!((port, op), (7, OP_STAT));
                    let mut reply = vec![0; BODY_OFF];
                    match body {
                        b"present" => {
                            reply = crate::server::reply();
                            assert!(cap >= reply.len() - BODY_OFF);
                        }
                        b"metadata-prefix" => reply.resize(BODY_OFF + 36, 0),
                        b"one-byte-short" => reply.resize(BODY_OFF + 47, 0),
                        b"one-byte-extra" => reply.resize(BODY_OFF + 49, 0),
                        b"truncated" => reply.push(0),
                        b"absent" => return Err(io::Error::from(io::ErrorKind::NotFound)),
                        b"denied" => return Err(io::Error::from(io::ErrorKind::PermissionDenied)),
                        b"timed-out" => return Err(io::Error::from(io::ErrorKind::TimedOut)),
                        _ => return Err(io::Error::from(io::ErrorKind::InvalidInput)),
                    }
                    reply.truncate(BODY_OFF + cap);
                    Ok(reply)
                }

                pub fn read_u32(b: &[u8], at: usize) -> u32 {
                    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
                }

                pub fn err(message: &'static str) -> io::Error {
                    io::Error::other(message)
                }
            }
        }
    }
}

#[test]
fn distinguishes_present_and_absent_paths() -> io::Result<()> {
    use sys::fs::nonos::attr::FileAttr;

    assert!(stat::exists(path::Path::new("present"))?);
    assert!(!stat::exists(path::Path::new("absent"))?);
    let FileAttr(size, dir, times, writable) = stat::lstat(path::Path::new("present"))?;
    assert_eq!((size, dir, times, writable), (5, true, [10, 20, 30], true));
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
