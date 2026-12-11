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

//! The boot line: the VirtualBox version of the host and that the pointer now
//! follows those of the host.

use nonos_libc::slice::bytes::debug_line;

use crate::req::HostVersion;

pub fn up(v: &HostVersion) {
    let mut line = [0u8; 80];
    let mut n = 0;
    let mut push = |bytes: &[u8]| {
        for &b in bytes.iter().take(line.len() - 1 - n) {
            line[n] = b;
            n += 1;
        }
    };
    push(b"driver.vmmdev: up, VirtualBox ");
    push(&dec(v.major as u32));
    push(b".");
    push(&dec(v.minor as u32));
    push(b".");
    push(&dec(v.build));
    push(b", mouse integration on");
    line[n] = b'\n';
    let _ = debug_line(&line[..n + 1]);
}

fn dec(v: u32) -> alloc::vec::Vec<u8> {
    let mut out = alloc::vec::Vec::new();
    let mut n = v;
    loop {
        out.insert(0, b'0' + (n % 10) as u8);
        n /= 10;
        if n == 0 {
            return out;
        }
    }
}
