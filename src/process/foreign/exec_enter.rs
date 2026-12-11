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
    let taken = crate::process::with_process(pid, |pcb| {
        (pcb.saved_user_context.lock().take(), pcb.get_tls_base())
    });
    let Some((ctx, tls)) = taken else { crate::process::terminate_current_with_signal(SIGSEGV) };
    // The new image starts with no SME state and TPIDR2_EL0 0, and the old
    // image FP/SIMD registers cleared.
    #[cfg(target_arch = "aarch64")]
    crate::arch::aarch64::fpu::guest::fresh_image();
    match ctx {
        // SAFETY: `c` passed `sane`, and this thread is the one running, so
        // its own address space is the one installed. The exec cleared the
        // thread pointer (`exec_swap::drop_tls`), so `tls` is zero here.
        Some(c) if sane(&c) => unsafe { resume(c, tls) },
        // Nothing to run.
        _ => crate::process::terminate_current_with_signal(SIGSEGV),
    }
}
