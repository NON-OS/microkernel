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

//! Whether an aarch64 secondary may run user code: when its registers, read
//! back, match those of the boot CPU. One that differs stays online for
//! interrupts and shootdowns, takes no process, and says what differs.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::arch::aarch64::user_cpu::admits_here;
use crate::smp::MAX_CPUS;

static READY: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

/// Settle it for `cpu`, the caller. False while the boot CPU has yet to say
/// what is asked.
pub(super) fn settled(cpu: usize) -> bool {
    let Some(answer) = admits_here() else { return false };
    if let Some(ready) = READY.get(cpu) {
        ready.store(answer.is_ok(), Ordering::Release);
    }
    if let Err((what, bits)) = answer {
        // The console lock may be waited on, and a shootdown must be answered
        // meanwhile; the idle loop masks for itself.
        crate::arch::enable_interrupts();
        let mut said = crate::sys::serial::Line::new();
        said.str(b"[SMP] cpu=").dec(cpu as u64).str(b" runs no user code: ");
        said.str(what.as_bytes()).str(b" differs from the boot CPU in ").hex(bits).end();
    }
    true
}

/// Whether `cpu_id` was found to match.
pub(super) fn is_ready(cpu_id: u32) -> bool {
    READY.get(cpu_id as usize).is_some_and(|ready| ready.load(Ordering::Acquire))
}
