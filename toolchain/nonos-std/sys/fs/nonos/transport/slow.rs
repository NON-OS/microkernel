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

//! A file call that takes a second or more is told on the debug line, so a
//! stalled vfs shows which op it held and how it ended.

use super::syscall::{sys3, tag4};

pub(super) const SLOW_MS: u64 = 1_000;

pub(super) fn now_ms() -> u64 {
    // SAFETY: uptime takes no arguments or buffers.
    let r = unsafe { sys3(tag4(b"MTMS"), 0, 0, 0) };
    u64::try_from(r).unwrap_or_default()
}

pub(super) fn slow(op: u16, took: u64, rc: i64, status: Option<i32>) {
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
