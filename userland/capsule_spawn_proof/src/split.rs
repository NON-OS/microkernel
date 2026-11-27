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

//! The child half of the split-streams checks: numbered lines to stderr and
//! to stdout, interleaved, far more to stderr than its pipe holds. A parent
//! reading both must get each stream whole, in order, and apart: no stderr
//! line in stdout or the other way round, and no deadlock with the child
//! blocked on a full stderr pipe while the parent waits on stdout.

use std::io::Write;

/// stderr lines, each exactly LINE bytes: 256 KiB.
pub const ERR_LINES: usize = 2048;
/// stdout lines, one after every STRIDE stderr lines.
pub const STRIDE: usize = 64;
pub const OUT_LINES: usize = ERR_LINES / STRIDE;
pub const LINE: usize = 128;
/// The exit code the parent checks for.
pub const CODE: i32 = 7;
/// What the panicking child's message carries.
pub const PANIC_MARK: &str = "split-panic-marker";

pub fn line(tag: &str, i: usize) -> Vec<u8> {
    let mut line = format!("{tag}{i:06}:").into_bytes();
    while line.len() < LINE - 1 {
        line.push(b'a' + (i % 26) as u8);
    }
    line.push(b'\n');
    line
}

pub fn run() -> i32 {
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    for i in 0..ERR_LINES {
        if err.write_all(&line("E", i)).is_err() {
            return 2;
        }
        if i % STRIDE == STRIDE - 1 && out.write_all(&line("O", i / STRIDE)).is_err() {
            return 3;
        }
    }
    CODE
}

/// A child that panics: its message must arrive on its stderr.
pub fn panic() -> i32 {
    panic!("{PANIC_MARK}");
}
