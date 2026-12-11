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

//! What vfs says when memory was short as it started: the budget it took
//! instead of the floor, or, with no heap at all, how far the kernel got.
//! A fixed buffer, as no heap may be there to format into.

use nonos_libc::heap_last_refusal;
use nonos_libc::slice::bytes::debug_line;

fn put_dec(out: &mut [u8], at: &mut usize, mut n: u64) {
    let mut d = [0u8; 20];
    let mut len = 0;
    loop {
        d[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    for i in (0..len).rev() {
        if *at < out.len() {
            out[*at] = d[i];
            *at += 1;
        }
    }
}

fn put(out: &mut [u8], at: &mut usize, s: &[u8]) {
    let n = s.len().min(out.len() - *at);
    out[*at..*at + n].copy_from_slice(&s[..n]);
    *at += n;
}

/// The heap was made for a client budget of `budget` bytes, under the floor.
pub fn smaller(budget: usize) {
    let (mut line, mut at) = ([0u8; 96], 0);
    put(&mut line, &mut at, b"[VFS] memory short at start: client budget ");
    put_dec(&mut line, &mut at, (budget >> 20) as u64);
    put(&mut line, &mut at, b" MiB, grown as it frees\n");
    let _ = debug_line(&line[..at]);
}

/// The heap of No start budget could be made: the pieces the kernel mapped of the
/// last one tried, and what it answered for the next.
pub fn no_heap() {
    let (mut line, mut at) = ([0u8; 128], 0);
    put(&mut line, &mut at, b"[VFS] no heap: ");
    if let Some(r) = heap_last_refusal() {
        put_dec(&mut line, &mut at, r.mapped as u64);
        put(&mut line, &mut at, b" of ");
        put_dec(&mut line, &mut at, r.wanted as u64);
        put(&mut line, &mut at, b" pieces of 64 MiB mapped, the next refused (");
        put_dec(&mut line, &mut at, r.returned.unsigned_abs());
        put(&mut line, &mut at, b")\n");
    } else {
        put(&mut line, &mut at, b"the kernel mapped none\n");
    }
    let _ = debug_line(&line[..at]);
}
