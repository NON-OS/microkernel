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

//! Leaving the kernel on a program the thread was not running when it entered.

use crate::arch::guest::{resume, sane};
use crate::process::signal::SIGSEGV;

pub(super) fn enter(pid: u32) -> ! {
    let ctx = crate::process::with_process(pid, |pcb| pcb.saved_user_context.lock().take());
    match ctx.flatten() {
        // SAFETY: `c` passed `sane`, and this thread is the one running, so
        // its own address space is the one installed.
        Some(c) if sane(&c) => unsafe { resume(c) },
        // Nothing to run.
        _ => crate::process::terminate_current_with_signal(SIGSEGV),
    }
}
