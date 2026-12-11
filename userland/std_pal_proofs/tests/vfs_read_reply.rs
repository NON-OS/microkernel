// NONOS Operating System (AGPL-3.0-or-later)
//! Drive standard file reads against VFS response bodies.

#![feature(core_io_borrowed_buf)]

use std::{io, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/file/read.rs"]
mod read;

struct File {
    fd: u32,
    port: u32,
}

mod sys {
    pub mod fs {
        pub mod nonos {
            pub mod transport {
                use std::io;

                pub const BODY_OFF: usize = 24;
                pub const OP_READ: u16 = 3;
                pub const PARTIAL: u32 = 1;
                pub const EOF: u32 = 2;
                pub const EXCESS: u32 = 3;
                pub const LIMIT: u32 = 4;
                pub const LIMIT_EXCESS: u32 = 5;

                pub fn getpid() -> u32 {
                    31
                }

                pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
                    assert_eq!(op, OP_READ);
                    assert_eq!(body[..4], getpid().to_le_bytes());
                    assert_eq!(body[4..8], 7u32.to_le_bytes());
                    let requested = u32::from_le_bytes(body[8..].try_into().unwrap()) as usize;
                    let received = match port {
                        PARTIAL => requested - 1,
                        EOF => 0,
                        EXCESS => requested + 1,
                        LIMIT => {
                            assert_eq!(requested, 65_536);
                            requested
                        }
                        LIMIT_EXCESS => {
                            assert_eq!(requested, 65_536);
                            requested + 1
                        }
                        _ => return Err(io::Error::from(io::ErrorKind::ConnectionAborted)),
                    };
                    let mut reply = vec![0; BODY_OFF];
                    reply.resize(BODY_OFF + received.min(cap), b'x');
                    Ok(reply)
                }
            }
        }
    }
}

use sys::fs::nonos::transport::*;

#[test]
fn accepts_short_reads_end_of_file_and_the_transfer_limit() -> io::Result<()> {
    let file = File { fd: 7, port: PARTIAL };
    let mut buf = [0; 3];
    assert_eq!(file.read(&mut buf)?, 2);
    assert_eq!(&buf, b"xx\0");
    assert_eq!(file.read_vectored(&mut [io::IoSliceMut::new(&mut buf)])?, 2);
    let mut borrowed = io::BorrowedBuf::from(&mut buf[..]);
    file.read_buf(borrowed.unfilled())?;
    assert_eq!(borrowed.filled(), b"xx");
    assert!(!file.is_read_vectored());

    assert_eq!(File { fd: 7, port: EOF }.read(&mut buf)?, 0);
    let mut large = vec![0; 65_537];
    assert_eq!(File { fd: 7, port: LIMIT }.read(&mut large)?, 65_536);
    assert_eq!(large[65_536], 0);
    Ok(())
}

#[test]
fn refuses_a_reply_larger_than_the_buffer_before_copying() {
    check_refusal(EXCESS, 3);
}

#[test]
fn refuses_a_reply_larger_than_the_transfer_limit_before_copying() {
    check_refusal(LIMIT_EXCESS, 65_537);
}

fn check_refusal(port: u32, size: usize) {
    let mut buf = vec![0; size];
    let error = File { fd: 7, port }.read(&mut buf).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(buf.iter().all(|&byte| byte == 0));
}
