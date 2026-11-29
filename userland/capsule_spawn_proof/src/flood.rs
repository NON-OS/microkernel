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

//! The child half of the stdout-flood check: 4096 numbered lines, 1 MiB in
//! all, written as fast as the kernel takes them, while the parent holds off
//! reading. Every line must reach the parent, in order: a pipe that is full
//! makes its writer wait, it does not lose what was written.

use std::io::Write;

/// Lines written, each exactly LINE bytes.
pub const LINES: usize = 4096;
pub const LINE: usize = 256;

pub fn run() -> i32 {
    let mut out = std::io::stdout().lock();
    for i in 0..LINES {
        // "000123:" then a filler that changes with the line, to the newline.
        let mut line = format!("{i:06}:");
        while line.len() < LINE - 1 {
            line.push((b'a' + (i % 26) as u8) as char);
        }
        line.push('\n');
        if out.write_all(line.as_bytes()).is_err() {
            return 2;
        }
    }
    if out.flush().is_err() {
        return 3;
    }
    0
}
