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

//! The console lines. They name the backdoor version and nothing the
//! host or the user did.

use nonos_libc::slice::bytes::debug_line;

const NAME: &[u8] = b"driver.vmmouse: ";

pub fn up(version: u32) {
    let mut d = [0u8; 20];
    line(&[b"up, backdoor version ", dec(u64::from(version), &mut d), b", absolute pointer on"]);
}

/// The first post of a run the kernel's input queue refused (dropped.rs).
pub fn dropping() {
    line(&[b"the system's input queue is full; pointer input is being dropped"]);
}

/// A run of refused posts has reached `n`.
pub fn dropping_still(n: u64) {
    let mut d = [0u8; 20];
    line(&[dec(n, &mut d), b" pointer events dropped so far; the queue is full"]);
}

/// Posts get through again: `n` were dropped in the run, `total` since start.
pub fn dropped(n: u64, total: u64) {
    let (mut a, mut b) = ([0u8; 20], [0u8; 20]);
    line(&[
        b"pointer input gets through again; ",
        dec(n, &mut a),
        b" events were dropped (",
        dec(total, &mut b),
        b" since start): the pointer may have jumped or a click gone missing",
    ]);
}

pub fn lost() {
    line(&[b"pointer lost, enabling it again"]);
}

pub fn back() {
    line(&[b"pointer back"]);
}

fn line(parts: &[&[u8]]) {
    let mut out = [0u8; 192];
    let mut n = 0;
    for &b in NAME.iter().chain(parts.iter().flat_map(|p| p.iter())) {
        if n == out.len() - 1 {
            break;
        }
        out[n] = b;
        n += 1;
    }
    out[n] = b'\n';
    let _ = debug_line(&out[..n + 1]);
}

fn dec(mut v: u64, buf: &mut [u8; 20]) -> &[u8] {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            return &buf[i..];
        }
    }
}
