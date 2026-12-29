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

use super::frame::{from_words, FRAME_WORDS};
use super::send_eoi::send_eoi;
use crate::interrupts::safety::set_interrupt_context;
use crate::interrupts::stats;
use crate::interrupts::timer;
use crate::process::userspace::types::UserContext;

/// Rust C-ABI body of the timer trampoline.
///
/// On entry, `ctx` points at a stack-resident region whose layout
/// matches the first 160 bytes of `UserContext` (15 GPRs + iretq
/// frame). The pointer is valid only for the duration of this call;
/// the trampoline reuses the memory on return. `fx` is the 512-byte
/// FXSAVE area the trampoline reloads the FPU from on the way out.
///
/// When the trap originated from CPL=3, this function snapshots the
/// frame onto the current PCB `saved_user_context` so the scheduler
/// resume hook can iretq back into the capsule via
/// `restore_user_context_iretq`. Replaces any prior snapshot: a
/// later context write overwrites earlier ones, and the scheduler
/// `take()`s the most recent one.
///
/// # Safety
/// Called only by the timer trampoline (exceptions.S), with `ctx` its
/// 160-byte frame and `fx` its FXSAVE area, both on this kernel stack.
#[no_mangle]
pub(crate) unsafe extern "C" fn timer_trap_handler(ctx: *mut UserContext, fx: *mut u8) {
    // SAFETY: `ctx` is the frame of the trampoline: 20 u64 words, 8-aligned,
    // on the kernel stack of this thread for the whole call. Only those 160
    // bytes are read; the trampoline writes nothing past them, so no
    // reference to a whole UserContext is made over this memory.
    let frame = from_words(unsafe { ctx.cast::<[u64; FRAME_WORDS]>().read() });
    let from_user = (frame.cs & 3) == 3;

    #[cfg(feature = "dbg-ring")]
    if from_user
        && (frame.cs != crate::process::userspace::USER_CS as u64
            || frame.ss != crate::process::userspace::USER_DS as u64)
    {
        crate::log::dbg_ring::dbg_emit_2u64(0x5346_0001, frame.cs, frame.ss);
    }

    #[cfg(feature = "nonos-dev-attest")]
    if from_user {
        let pid = crate::process::CURRENT_PID.load(core::sync::atomic::Ordering::Relaxed);
        crate::process::stuck::user_tick(pid, frame.rip, frame.rsp);
    }
    if from_user {
        if let Some(pcb) = crate::process::current_process() {
            let snapshot = UserContext {
                r15: frame.r15,
                r14: frame.r14,
                r13: frame.r13,
                r12: frame.r12,
                r11: frame.r11,
                r10: frame.r10,
                r9: frame.r9,
                r8: frame.r8,
                rdi: frame.rdi,
                rsi: frame.rsi,
                rbp: frame.rbp,
                rbx: frame.rbx,
                rdx: frame.rdx,
                rcx: frame.rcx,
                rax: frame.rax,
                rip: frame.rip,
                cs: frame.cs,
                rflags: frame.rflags,
                rsp: frame.rsp,
                ss: frame.ss,
                fs_base: 0,
                gs_base: 0,
            };
            *pcb.saved_user_context.lock() = Some(snapshot);
        }
    }

    // The interrupt-context guard ends before the tick work: on_timer_interrupt
    // can switch away, and a guard held across the switch dropped on whatever
    // CPU the task resumed on, or never, so the per-CPU depth drifted
    // (NKA-2026-152).
    {
        let _ctx_guard = set_interrupt_context();
        stats::increment_timer();
        // EOI before the tick work: on_timer_interrupt can preempt-switch away
        // inside this interrupt, and a deferred EOI leaves the timer vector
        // in-service at the LAPIC: no further ticks, sleep wakeups, or
        // preemption until the preempted context happens to resume. Sending it
        // here is safe: IF stays clear until the iretq, so the handler cannot
        // re-enter; a next tick pends and fires after the return.
        send_eoi();
    }
    crate::process::accounting::set_tick_origin(from_user);
    // Before the firing arms the timer again: how late it came (held_off.rs).
    #[cfg(feature = "nonos-dev-attest")]
    crate::interrupts::timer::held_off::look(from_user, frame.rip);
    timer::on_timer_fire();
    /*
     * Back here means this frame, not the snapshot, is what resumes: either
     * no switch happened or the task came back on its kernel context. A
     * snapshot left behind would later resume the task at this old rip, so a
     * guest parked in a syscall woke inside code it had already left.
     */
    if from_user {
        if let Some(pcb) = crate::process::current_process() {
            *pcb.saved_user_context.lock() = None;
        }
    }
    crate::process::exit::reclaim_at_tick(from_user);
    if from_user {
        // SAFETY: `ctx` and `fx` are the frame and FPU area the trampoline
        // passed in and restores from (the contract of this function).
        unsafe { super::guest_stop::on_user_tick(ctx, fx) };
    }
}
