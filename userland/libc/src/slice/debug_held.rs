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

//! A diagnostic line only from a process that holds Debug. A capsule whose
//! manifest lacks Debug has every MkDebug refused, and the kernel logs each
//! refusal; such a capsule asks once (MkCapCheck on its own pid) and then
//! writes nothing, rather than a refusal per line.

use core::sync::atomic::{AtomicU8, Ordering};

use super::super::syscall::{call_raw, N_MK_CAP_CHECK, N_MK_DEBUG, N_MK_GETPID};

/// The Debug capability bit.
pub const CAP_DEBUG: u64 = 0x100;

/// What the kernel said: 0 not asked yet, 1 not held, 2 held.
static HELD: AtomicU8 = AtomicU8::new(0);

/// Whether this process holds Debug, asked of the kernel once.
pub fn debug_held() -> bool {
    if HELD.load(Ordering::Relaxed) == 0 {
        // SAFETY: neither call takes a pointer; each argument is a plain word.
        let pid = unsafe { call_raw(N_MK_GETPID, [0; 6]) } as u64;
        // SAFETY: MkCapCheck takes the pid and a capability bit as plain
        // words; no pointer goes in or out.
        let held = unsafe { call_raw(N_MK_CAP_CHECK, [pid, CAP_DEBUG, 0, 0, 0, 0]) } == 1;
        HELD.store(if held { 2 } else { 1 }, Ordering::Relaxed);
    }
    HELD.load(Ordering::Relaxed) == 2
}

/// `line` on the boot serial when this process holds Debug; 0 without a
/// call when it does not, and EINVAL for an empty line.
pub fn debug_line_if_held(line: &[u8]) -> i64 {
    if line.is_empty() {
        return -22;
    }
    if !debug_held() {
        return 0;
    }
    // SAFETY: `line` is borrowed for the call, which only reads its length.
    unsafe { call_raw(N_MK_DEBUG, [line.as_ptr() as u64, line.len() as u64, 0, 0, 0, 0]) }
}
