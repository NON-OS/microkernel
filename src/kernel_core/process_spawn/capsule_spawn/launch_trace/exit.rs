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

//! The line of a launch that ends before its first frame: a run such as the
//! terminal `linux true`, which never draws. It carries the clock at the
//! spawn call and at the exit, so a host reads a whole run, spawn to exit,
//! from one line (tools/nonos_records/parse.py).

use super::line::{render, stamps, Text};

/// `status` is the exit code of the process, None when it was killed or
/// ended on a fault.
pub(crate) fn on_exit(pid: u32, status: Option<i32>) {
    // Read first: the stamp is when the process ended, not when the table
    // lock was won.
    let at = crate::time::now_ns();
    if let Some(r) = super::live::take(pid) {
        let mut t = Text::new();
        render(&r, b"exit", &mut t);
        stamps(&r, status, at, &mut t);
        crate::sys::serial::println(t.as_bytes());
    }
}
