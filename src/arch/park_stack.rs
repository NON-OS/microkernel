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


//! Where a CPU that has nothing left to run waits.
//!
//! A CPU parks from the exit of the process it was running, on that
//! process's kernel stack. While it waits there the stack cannot be freed,
//! so the deferred release of exited processes' stacks (process_spawn::
//! pending_stack_free) runs only on a CPU that has a process again, and a
//! CPU that stays idle keeps the last ones it queued for as long as it
//! does. On aarch64 every CPU has a stack of its own in the stack window,
//! which only idle and parked code runs on: a parked CPU moves there first,
//! and a tick taken while it waits there may release stacks, its own last
//! one included.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::smp::MAX_CPUS;

static ON_OWN_STACK: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

/// Continue in `f` on this CPU's own stack where it has one, where it is
/// otherwise. Never returns.
pub(crate) fn run_parked(f: extern "C" fn(*const ()) -> !) -> ! {
    #[cfg(target_arch = "aarch64")]
    {
        let cpu = crate::arch::aarch64::cpu::id::cpu_id();
        if let (Some(top), Some(flag)) =
            (crate::arch::aarch64::mmu::cpu_stack_top(cpu), ON_OWN_STACK.get(cpu))
        {
            flag.store(true, Ordering::Release);
            // SAFETY: this CPU's own window stack, which only its idle and
            // parked code runs on. The CPU is running a thread's stack now,
            // so whatever idle or interrupt frames were left there belong to
            // nothing that will return into them: a switch to a process does
            // not come back to its caller once it has switched.
            unsafe { crate::arch::aarch64::boot::stack::run_on(top, core::ptr::null(), f) }
        }
    }
    f(core::ptr::null())
}

/// Whether this CPU, idle with no process, is waiting on its own stack
/// rather than on the stack of the process it last ran.
pub(crate) fn parked_on_own_stack() -> bool {
    let cpu = crate::arch::cpu::dense_cpu_index().unwrap_or(0);
    ON_OWN_STACK.get(cpu).is_some_and(|f| f.load(Ordering::Acquire))
}
