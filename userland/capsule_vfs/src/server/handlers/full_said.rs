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

//! A keep the store has no room for, said in plain words: the first refusal
//! of the boot names the program that asked and says that nothing kept was
//! touched, and the count of refusals is said at the 100th and each power
//! of ten on (persist_said_rule), so a program that keeps asking does not
//! fill the console. The refusal itself is the appender's, written before a
//! sector is (store_write.rs).

use core::sync::atomic::{AtomicU64, Ordering};

use alloc::format;
use nonos_libc::slice::bytes::debug_line;

use super::persist_said_rule::said_at;
use crate::blk::error::BlkError;

static REFUSED: AtomicU64 = AtomicU64::new(0);

/// Say `written` when it is the store refusing for room, for program `pid`;
/// `written` is handed back as it came.
pub fn noted(written: Result<(), BlkError>, pid: u32) -> Result<(), BlkError> {
    if written == Err(BlkError::NoSpace) {
        refused(pid);
    }
    written
}

fn refused(pid: u32) {
    let n = REFUSED.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if !said_at(n) {
        return;
    }
    let line = if n == 1 {
        format!(
            "[VFS] the disk is full: the store has no room to keep a file (pid {pid}); every file \
             it keeps is as it was, and removing one makes room\n"
        )
    } else {
        format!("[VFS] the disk is full: {n} keeps refused for room this boot\n")
    };
    let _ = debug_line(line.as_bytes());
}
