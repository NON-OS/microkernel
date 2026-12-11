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

//! Send a VFS request and return a reply after checking its frame.

use super::consts::BODY_OFF;
use super::err::{err, vfs_err};
use super::frame::{frame, reply_status};
use super::syscall::{sys3, sys6, tag4};
use crate::io;
use crate::vec::Vec;

const VFS_CALL_MS: u64 = 30_000;

/// Issue one operation and preserve transport, framing and service errors.
pub(crate) fn call(port: u32, op: u16, body: &[u8], reply_cap: usize) -> io::Result<Vec<u8>> {
    let tx = frame(op, body);
    let mut rx = crate::vec![0u8; BODY_OFF + reply_cap];
    let began = now_ms();
    // SAFETY: both buffers are live for the call and passed with their lengths.
    let n = unsafe {
        sys6(
            tag4(b"MICL"),
            port as u64,
            tx.as_ptr() as u64,
            tx.len() as u64,
            rx.as_mut_ptr() as u64,
            rx.len() as u64,
            VFS_CALL_MS,
        )
    };
    let received = usize::try_from(n).ok().and_then(|len| rx.get(..len));
    let status = received.and_then(|reply| reply_status(&tx, reply));
    let took = now_ms().saturating_sub(began);
    if took >= SLOW_MS {
        slow(op, took, n, status);
    }
    let Some(status) = status else {
        return Err(if n < 0 {
            err("vfs ipc failed")
        } else {
            io::Error::new(io::ErrorKind::InvalidData, "invalid VFS reply frame")
        });
    };
    if status != 0 {
        return Err(vfs_err(status));
    }
    rx.truncate(n as usize);
    Ok(rx)
}

/// Read a little-endian word, or zero when absent.
pub(crate) fn read_u32(b: &[u8], off: usize) -> u32 {
    b.get(off..off.saturating_add(4))
        .and_then(|word| word.try_into().ok())
        .map_or(0, u32::from_le_bytes)
}

const SLOW_MS: u64 = 1_000;

fn now_ms() -> u64 {
    // SAFETY: uptime takes no arguments or buffers.
    let r = unsafe { sys3(tag4(b"MTMS"), 0, 0, 0) };
    u64::try_from(r).unwrap_or_default()
}

fn slow(op: u16, took: u64, rc: i64, status: Option<i32>) {
    let mut line = [0u8; 96];
    let mut at = put(&mut line, 0, b"[vfs] op ");
    at = num(&mut line, at, op as u64);
    at = put(&mut line, at, b" took ");
    at = num(&mut line, at, took);
    at = put(&mut line, at, b" ms, ");
    match status {
        Some(s) if s < 0 => {
            at = put(&mut line, at, b"status -");
            at = num(&mut line, at, s.unsigned_abs() as u64);
        }
        Some(s) => {
            at = put(&mut line, at, b"status ");
            at = num(&mut line, at, s as u64);
        }
        None if rc < 0 => {
            at = put(&mut line, at, b"no answer, rc -");
            at = num(&mut line, at, rc.unsigned_abs());
        }
        None => at = put(&mut line, at, b"invalid answer"),
    }
    at = put(&mut line, at, b"\n");
    // SAFETY: the initialized prefix of line is borrowed until the call returns.
    unsafe { sys3(tag4(b"MDBG"), line.as_ptr() as u64, at as u64, 0) };
}

fn put(line: &mut [u8], at: usize, bytes: &[u8]) -> usize {
    let n = bytes.len().min(line.len() - at);
    line[at..at + n].copy_from_slice(&bytes[..n]);
    at + n
}

fn num(line: &mut [u8], at: usize, mut v: u64) -> usize {
    let mut digits = [0u8; 20];
    let mut i = digits.len();
    loop {
        i -= 1;
        digits[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    put(line, at, &digits[i..])
}
