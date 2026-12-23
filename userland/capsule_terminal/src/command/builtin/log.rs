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

//! `log`: the last of what the kernel wrote to its serial console, read back
//! with `mk_log_tail`, for a machine with no serial port. `log` alone shows
//! the newest lines; `log rtl tpm` only the lines naming any word given.
//! `log > f` keeps them in a file like any command's output. Each line shown
//! is said once more on serial as `[LOG] <line>` (`log_lines`), so a boot
//! check of the test image reads, in its own span of the serial log, what
//! the boot said before the console opened.

use alloc::vec;

use nonos_libc::mk_log_tail;

use super::log_lines::{said, shown};
use crate::command::output::Output;

/* The kernel keeps the first 64 KiB of the boot and the last 64 KiB. */
const KEPT: usize = 128 * 1024;

pub fn run(out: &mut Output<'_>, argv: &[&[u8]]) {
    let words = &argv[1.min(argv.len())..];
    let mut buf = vec![0u8; KEPT];
    let rc = mk_log_tail(&mut buf);
    if rc < 0 {
        out.writeln_error(
            b"log: the kernel would not hand over its log (this terminal needs AttestRead)",
        );
        return;
    }
    let lines = shown(&buf[..rc as usize], words);
    if lines.is_empty() {
        out.writeln(b"log: no line matches");
    }
    for line in lines {
        out.writeln(line);
        for piece in said(line).chunks(256) {
            let _ = nonos_libc::slice::bytes::debug_line(piece);
        }
    }
}
