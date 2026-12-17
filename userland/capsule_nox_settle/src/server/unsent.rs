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

//! A reply the kernel would not take. Its caller is left to time out, so the
//! line is the one trace of a reply sent to the wrong place. Said at the 1st,
//! 2nd, 4th, 8th failure and so on, so a broken route cannot fill the log.

use core::sync::atomic::{AtomicU64, Ordering};

use alloc::format;

static FAILED: AtomicU64 = AtomicU64::new(0);

/// Note that the reply for `op` was refused with `rc`.
pub fn said_unsent(op: u16, rc: i64) {
    let n = FAILED.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if !n.is_power_of_two() {
        return;
    }
    let line = format!("[nox_settle] reply to op {op} refused: rc={rc}, {n} so far\n");
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(line.as_ref());
}
