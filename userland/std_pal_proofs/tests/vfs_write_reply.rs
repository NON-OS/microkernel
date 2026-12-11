// NONOS Operating System (AGPL-3.0-or-later)
//! Drive the standard file writer against VFS write response bodies.

use std::{io, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/file/write.rs"]
mod write;

struct File {
    port: u32,
    fd: u32,
}

mod sys {
    pub mod fs {
        pub mod nonos {
            pub mod transport {
                use std::io;

                pub const BODY_OFF: usize = 24;
                pub const OP_WRITE: u16 = 4;
                pub const PARTIAL: u32 = 1;
                pub const FULL: u32 = 2;
                pub const MISSING: u32 = 3;
                pub const SHORT: u32 = 4;
                pub const EXCESS_COUNT: u32 = 5;
                pub const EXTRA_BYTES: u32 = 6;

                pub fn getpid() -> u32 {
                    31
                }

                pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
                    assert_eq!(op, OP_WRITE);
                    assert_eq!(body[..4], getpid().to_le_bytes());
                    assert_eq!(body[4..8], 7u32.to_le_bytes());
                    assert_eq!(body.len(), 11);
                    let data = match port {
                        PARTIAL => &[2, 0, 0, 0][..],
                        FULL => &[3, 0, 0, 0],
                        MISSING => &[],
                        SHORT => &[1, 0, 0],
                        EXCESS_COUNT => &[4, 0, 0, 0],
                        EXTRA_BYTES => &[3, 0, 0, 0, 9],
                        _ => return Err(io::Error::from(io::ErrorKind::ConnectionAborted)),
                    };
                    let mut reply = vec![0; BODY_OFF];
                    reply.extend_from_slice(&data[..data.len().min(cap)]);
                    Ok(reply)
                }
            }
        }
    }
}

use sys::fs::nonos::transport::*;

#[test]
fn accepts_full_and_partial_counts() -> io::Result<()> {
    let file = File { port: PARTIAL, fd: 7 };
    assert_eq!(file.write(b"abc")?, 2);
    assert_eq!(file.write_vectored(&[io::IoSlice::new(b""), io::IoSlice::new(b"abc")])?, 2);
    assert!(!file.is_write_vectored());
    file.flush()?;
    file.fsync()?;
    file.datasync()?;
    assert_eq!(File { port: FULL, fd: 7 }.write(b"abc")?, 3);
    Ok(())
}

#[test]
fn refuses_missing_or_short_counts() {
    for port in [MISSING, SHORT] {
        assert_eq!(
            File { port, fd: 7 }.write(b"abc").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}

#[test]
fn refuses_excess_counts_and_extra_bytes() {
    for port in [EXCESS_COUNT, EXTRA_BYTES] {
        assert_eq!(
            File { port, fd: 7 }.write(b"abc").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
