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

//! x86_64 entry to user mode: the first entry at an address and stack, and
//! the return from a saved interrupt frame.

use super::constants::{USER_CS, USER_DS, USER_RFLAGS};
use super::types::InterruptFrame;

#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn jump_to_usermode(entry: u64, stack: u64, arg: u64) -> ! {
    // Iretq frame order (top of stack last, popped by CPU first):
    //   ss      = USER_DS
    //   rsp     = caller-supplied user stack (rsi)
    //   rflags  = USER_RFLAGS
    //   cs      = USER_CS
    //   rip     = caller-supplied entry (rdi)
    core::arch::naked_asm!(
        "mov ax, {ds}",
        "mov ds, ax",
        "mov es, ax",
        "mov fs, ax",
        "mov gs, ax",
        "push {ds}",
        "push rsi",
        "push {flags}",
        "push {cs}",
        "push rdi",
        "mov rdi, rdx",
        "xor rax, rax",
        "xor rbx, rbx",
        "xor rcx, rcx",
        "xor rdx, rdx",
        "xor rsi, rsi",
        "xor rbp, rbp",
        "xor r8, r8",
        "xor r9, r9",
        "xor r10, r10",
        "xor r11, r11",
        "xor r12, r12",
        "xor r13, r13",
        "xor r14, r14",
        "xor r15, r15",
        "swapgs",
        crate::security::hardening::spectre_mitigations::verw_to_user!(),
        "iretq",
        cs = const USER_CS as u64,
        ds = const USER_DS as u64,
        flags = const USER_RFLAGS,
    );
}

/// Enters user mode with the IRETQ frame at `frame`.
///
/// # Safety
/// `frame` is a live InterruptFrame, and the address space of the thread, kernel
/// stack (TSS and GS) and FPU state are loaded on this CPU.
pub unsafe fn return_to_usermode(frame: *const InterruptFrame) -> ! {
    // SAFETY: `frame` is live (this fn contract), read only.
    let f = unsafe { &*frame };
    const USER_SPACE_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
    if f.rip > USER_SPACE_MAX || f.rsp > USER_SPACE_MAX || f.rsp == 0 {
        crate::sys::serial::println(b"[FATAL] Invalid user frame");
        crate::boot::panic::fatal()
    }

    {
        use core::sync::atomic::{AtomicU32, Ordering};
        static FIRST_ENTRY_SHOWN: AtomicU32 = AtomicU32::new(0);
        if FIRST_ENTRY_SHOWN.fetch_add(1, Ordering::Relaxed) < 64 {
            // One write, so the line of another CPU never lands inside it.
            let pid = crate::process::current_pid().unwrap_or(0) as u64;
            let mut l = crate::sys::serial::Line::new();
            l.str(b"[USER-FIRST] pid=").hex(pid).str(b" rip=").hex(f.rip).end();
        }
    }

    #[cfg(feature = "nonos-user-entry-proof")]
    {
        let cr3 = crate::arch::paging::read_root();
        let cpu_id = crate::smp::percpu::current().cpu_id;
        if !crate::arch::x86_64::diag::assert_user_entry(cr3, f.rip, f.rsp, cpu_id) {
            crate::sys::serial::println(b"[USER-PROOF] halting before iretq");
            crate::arch::halt_loop();
        }
    }

    // SAFETY: RIP and RSP are user addresses (checked above) and the rest is
    // the function contract. The entry routine builds the IRETQ frame from `frame`.
    unsafe { return_to_usermode_asm(frame) }
}

#[unsafe(naked)]
unsafe extern "C" fn return_to_usermode_asm(frame: *const InterruptFrame) -> ! {
    core::arch::naked_asm!(
        "mov rsp, rdi",
        "mov ax, {ds}",
        "mov ds, ax",
        "mov es, ax",
        "swapgs",
        crate::security::hardening::spectre_mitigations::verw_to_user!(),
        "iretq",
        ds = const USER_DS as u64,
    );
}
