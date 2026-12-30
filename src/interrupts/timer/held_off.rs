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

//! Says, on a development kernel, a CPU that held interrupts off past
//! `HELD_OFF_MS` (held_off_rule.rs), from the timer firing that came late.
//! A firing taken in user mode, or one that ended the idle halt, found
//! interrupts open, so its lateness is the CPU not running, and is not
//! said. Try-only writer, fixed buffer: it
//! runs in the timer interrupt.

use core::sync::atomic::{AtomicU32, Ordering};

use super::held_off_rule::{held_off, late_ms, line, LINES_MAX, LINE_MAX};

static SAID: AtomicU32 = AtomicU32::new(0);

/// The timer firing now interrupted kernel code at `rip`, unless
/// `from_user`. Read before the firing arms the timer again.
pub(crate) fn look(from_user: bool, rip: u64) {
    if !held_off(from_user, crate::process::accounting::is_idle()) {
        return;
    }
    let Some(ms) = late_ms(crate::time::now_ns(), crate::arch::wake_timer::armed_ns()) else {
        return;
    };
    if SAID.fetch_add(1, Ordering::Relaxed) >= LINES_MAX {
        return;
    }
    let mut out = [0u8; LINE_MAX];
    let n = line(&mut out, crate::smp::cpu_id() as u64, ms, rip);
    let _ = crate::sys::serial::core::try_write_line(&out[..n]);
}
