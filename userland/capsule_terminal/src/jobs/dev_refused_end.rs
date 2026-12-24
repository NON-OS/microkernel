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

//! The end of a program `nonos dev run` started: the kernel log read once
//! (`mk_log_tail`, as `log` reads it) and what dev_refused.rs says of the
//! program's refusals written below its output, each also said on serial as
//! `[DEV-REFUSED] <line>` for a boot check to read.

use alloc::vec;

use nonos_libc::mk_log_tail;

use super::dev_gates::GATES;
use super::dev_refused::{said, DevApp};
use crate::command::output::Output;

/* The kernel keeps the first 64 KiB of the boot and the last 64 KiB. */
const KEPT: usize = 128 * 1024;

pub(super) fn say_refused(app: &DevApp, pid: u32, out: &mut Output<'_>) {
    let mut buf = vec![0u8; KEPT];
    let rc = mk_log_tail(&mut buf);
    if rc <= 0 {
        return;
    }
    write_refused(app, pid, &buf[..(rc as usize).min(KEPT)], out);
}

/// What dev_refused.rs says of the refusals of `app`, run as `pid`, in the
/// kernel log `tail`: written below its output, and said on serial.
pub fn write_refused(app: &DevApp, pid: u32, tail: &[u8], out: &mut Output<'_>) {
    for line in said(app, pid, tail, nonos_dev::WORDS, GATES) {
        out.writeln_error(line.as_bytes());
        let serial = [&b"[DEV-REFUSED] "[..], line.as_bytes()].concat();
        for piece in serial.chunks(256) {
            let _ = nonos_libc::slice::bytes::debug_line(piece);
        }
    }
}
