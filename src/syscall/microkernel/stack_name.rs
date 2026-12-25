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

//! An inbox name made on the stack: a prefix and a number in decimal, as
//! `format!("{prefix}{n}")` makes it, at most 32 bytes, so a call that
//! names an inbox asks the heap for nothing.

const ROOM: usize = 32;

pub(crate) struct StackName {
    bytes: [u8; ROOM],
    len: usize,
}

impl StackName {
    /// `prefix` then `n` in decimal; a prefix with no room for every u64
    /// is cut, which no prefix of these calls is.
    pub(crate) fn of(prefix: &str, n: u64) -> StackName {
        let mut name = StackName { bytes: [0; ROOM], len: 0 };
        for &b in prefix.as_bytes().iter().take(ROOM - 20) {
            name.bytes[name.len] = b;
            name.len += 1;
        }
        let mut digits = [0u8; 20];
        let mut count = 0;
        let mut rest = n;
        loop {
            digits[count] = b'0' + (rest % 10) as u8;
            count += 1;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        for &d in digits[..count].iter().rev() {
            name.bytes[name.len] = d;
            name.len += 1;
        }
        name
    }

    /// The inbox `proc.<pid>`.
    pub(crate) fn proc(pid: u32) -> StackName {
        StackName::of("proc.", u64::from(pid))
    }

    pub(crate) fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}
