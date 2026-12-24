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

//! Each program's refused persists this boot, counted by its pid and said
//! by persist_said_rule. The first CALLERS programs have a count each; any
//! after them share one, said as the others.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use alloc::format;
use nonos_libc::slice::bytes::debug_line;

use super::persist_said_rule::said_at;

/// How many programs have a count of their own.
pub const CALLERS: usize = 32;

/// Each slot's pid, plus one: zero is a slot no program holds yet.
static PIDS: [AtomicU32; CALLERS] = [const { AtomicU32::new(0) }; CALLERS];
static COUNTS: [AtomicU64; CALLERS] = [const { AtomicU64::new(0) }; CALLERS];
static OTHERS: AtomicU64 = AtomicU64::new(0);

/// The count of `pid`, or of the others once every slot is held.
fn count_of(pid: u32) -> Option<&'static AtomicU64> {
    let key = pid.wrapping_add(1);
    for (slot, count) in PIDS.iter().zip(COUNTS.iter()) {
        match slot.compare_exchange(0, key, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return Some(count),
            Err(held) if held == key => return Some(count),
            Err(_) => {}
        }
    }
    None
}

/// Count one refused persist of `pid`, and say it when the rule says so.
pub fn refused(pid: u32) {
    let mine = count_of(pid);
    let n = mine.unwrap_or(&OTHERS).fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if !said_at(n) {
        return;
    }
    let line = match (mine, n) {
        (Some(_), 1) => format!(
            "[VFS] refused persist: amnesic boot (pid {pid}); its next refusals this boot are \
             counted, not each said\n"
        ),
        (Some(_), n) => {
            format!("[VFS] refused persist: amnesic boot (pid {pid}); {n} refusals this boot\n")
        }
        (None, n) => format!(
            "[VFS] refused persist: amnesic boot (pid {pid}, one of the programs past the first \
             {CALLERS}); {n} refusals of theirs this boot\n"
        ),
    };
    let _ = debug_line(line.as_bytes());
}
