// NONOS Operating System (AGPL-3.0-or-later)
//! File calls check the complete reply before taking the status.

use std::{io, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/call.rs"]
mod call;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/frame.rs"]
mod frame;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/transport/slow.rs"]
mod slow;

mod consts {
    pub const STATUS_OFF: usize = 20;
    pub const BODY_OFF: usize = 24;
    pub const MAGIC: u32 = 0x4e4f_5646;
}

mod err {
    use std::io;

    pub fn err(message: &'static str) -> io::Error {
        io::Error::other(message)
    }

    pub fn vfs_err(status: i32) -> io::Error {
        assert_eq!(status, -2);
        io::Error::from(io::ErrorKind::NotFound)
    }
}

mod syscall {
    pub fn tag4(b: &[u8; 4]) -> i64 {
        i64::from(u32::from_le_bytes(*b))
    }

    pub unsafe fn sys3(_: i64, _: u64, _: u64, _: u64) -> i64 {
        0
    }

    pub unsafe fn sys6(_: i64, port: u64, tx: u64, len: u64, rx: u64, cap: u64, _: u64) -> i64 {
        assert!(len >= 20);
        // SAFETY: the mounted caller passes the live request and its length.
        let req = unsafe { std::slice::from_raw_parts(tx as *const u8, len as usize) };
        let mut reply = req[..20].to_vec();
        let data = [1u8, 2, 3, 4];
        reply[16..20].copy_from_slice(&8u32.to_le_bytes());
        reply.extend_from_slice(&0i32.to_le_bytes());
        reply.extend_from_slice(&data);
        match port {
            1 => {}
            2 => reply[0] ^= 1,
            3 => reply[4] ^= 1,
            4 => reply[6] ^= 1,
            5 => reply[12] ^= 1,
            6 => reply[16] ^= 1,
            8 => reply[8] ^= 1,
            9 => assert_eq!(req[8..12], [1, 0, 0, 0], "flags, then the reserved word"),
            7 => {
                reply.truncate(24);
                reply[16..20].copy_from_slice(&4u32.to_le_bytes());
                reply[20..24].copy_from_slice(&(-2i32).to_le_bytes());
            }
            _ => return -5,
        }
        let count = reply.len().min(cap as usize);
        // SAFETY: the mounted caller passes its writable reply buffer, and
        // count is no larger than either buffer.
        unsafe { std::ptr::copy_nonoverlapping(reply.as_ptr(), rx as *mut u8, count) };
        count as i64
    }
}

#[test]
fn accepts_a_complete_reply_and_preserves_service_errors() -> io::Result<()> {
    let reply = call::call(1, 5, b"", 4)?;
    assert_eq!(call::read_u32(&reply, 24), 0x0403_0201);
    let status = call::call(7, 5, b"", 4).unwrap_err();
    assert_eq!(status.kind(), io::ErrorKind::NotFound);
    Ok(())
}

#[test]
fn rejects_a_different_header() {
    for port in 2..=5 {
        let error = call::call(port, 5, b"", 4).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}

#[test]
fn carries_request_flags_and_rejects_a_reply_without_them() -> io::Result<()> {
    call::call_flagged(9, 5, 1, b"", 4)?;
    let error = call::call_flagged(8, 5, 1, b"", 4).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    Ok(())
}

#[test]
fn rejects_a_length_mismatch_or_clipped_reply() {
    for (port, cap) in [(6, 4), (1, 3)] {
        let error = call::call(port, 5, b"", cap).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
