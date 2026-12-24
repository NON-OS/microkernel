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

//! The line a fetch leaves on the debug log as it ends: the status it was
//! answered with, or that none came. Never the host, the path or the body,
//! so a recorded boot shows a fetch worked and nothing of what it fetched.

use alloc::vec::Vec;

const ANSWERED: &[u8] = b"[TERM-HTTP] fetch answered with status ";
pub const NOT_ANSWERED: &[u8] = b"[TERM-HTTP] fetch not answered\n";

/// The line for a fetch answered with `status`, or never answered (None).
pub fn line(status: Option<u16>) -> Vec<u8> {
    let Some(status) = status else {
        return Vec::from(NOT_ANSWERED);
    };
    let mut line = Vec::from(ANSWERED);
    let mut digits = [0u8; 5];
    let mut n = status;
    let mut k = digits.len();
    loop {
        k -= 1;
        digits[k] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    line.extend_from_slice(&digits[k..]);
    line.push(b'\n');
    line
}
