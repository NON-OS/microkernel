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

//! Deliberate exceptions for the aarch64 boot lane.
//!
//! Each feature here compiles one exception into the boot path at a fixed
//! point, and the lane asserts the exact line the kernel prints for it. What is
//! under test is that an exception this kernel does not resume from is named,
//! with its syndrome, before the CPU parks. No profile enables either feature,
//! so no shipped image carries them.
//!
//! Neither function returns, but both are typed as returning, so the boot code
//! after each call site stays reachable to the compiler and a proof build
//! carries the same warnings as the image it stands in for.

/// `brk #0x5350` taken while EL1 runs on SP_EL0, which lands in the SP_EL0
/// vector group this kernel never uses. Runs with the MMU off, before the
/// device tree is read, so it also proves the vectors are live that early.
/// The syndrome is fixed by the architecture: EC 0x3C, IL set, the immediate
/// in the ISS, so ESR_EL1 reads 0xF2005350. SP_EL0 is loaded with a value
/// nothing else would hold, so the lane can check the vector saved the stack
/// pointer the interrupted code was on rather than its own.
#[cfg(feature = "nonos-trap-proof-sp0")]
pub(super) fn sp_el0_vector() {
    const SP_EL0_MARK: u64 = 0x0000_5350_5350_5350;
    // SAFETY: SP_EL0 is written while SPSel still selects SP_EL1, where the
    // write is permitted. The SP switch and the breakpoint are one asm block,
    // so nothing runs on SP_EL0 in between. The exception is taken on SP_EL1,
    // which still holds the boot stack, and its handler never returns.
    unsafe {
        core::arch::asm!(
            "msr sp_el0, {mark}",
            "msr spsel, #0",
            "brk #0x5350",
            mark = in(reg) SP_EL0_MARK,
            options(noreturn, nostack)
        );
    }
}

/// A kernel read of a virtual address no boot table describes. Level 0 entry
/// 128 of the boot tables is never filled, so the walk stops there with a
/// level 0 translation fault. Runs after the MMU is on, so the report goes
/// through the trap contract and the serial lock is live.
#[cfg(feature = "nonos-trap-proof-kernel-abort")]
pub(super) fn kernel_data_abort() {
    const UNMAPPED: u64 = 0x0000_4000_0000_0000;
    // An address chosen to be nowhere, not a physical one: counted by
    // run-static-checks.sh.
    #[cfg_attr(target_os = "none", allow(fuzzy_provenance_casts))]
    let at = UNMAPPED as *const u64;
    // SAFETY: nothing maps UNMAPPED, so the read faults and never returns
    // data; the fault is terminal and the CPU parks in the trap path.
    let value = unsafe { core::ptr::read_volatile(at) };
    crate::sys::serial::Line::new()
        .str(b"[TRAP-PROOF] read of an unmapped address returned ")
        .hex(value)
        .end();
    crate::arch::aarch64::cpu::halt()
}

/// Recurse until this CPU's stack runs out, which only the stack window's
/// guard and the vectors' stack check stop.
#[cfg(any(feature = "nonos-trap-proof-stack-overflow", feature = "nonos-trap-proof-thread-stack"))]
pub(in crate::arch::aarch64::boot) fn overflow_this_stack() -> ! {
    crate::sys::serial::Line::new()
        .str(b"[TRAP-PROOF] cpu=")
        .dec(crate::arch::aarch64::cpu::id::cpu_id() as u64)
        .str(b" recursing from sp=")
        .hex(super::stack::current_stack_pointer())
        .end();
    let depth = descend(0);
    crate::sys::serial::Line::new().str(b"[TRAP-PROOF] recursion came back at depth ").dec(depth).end();
    crate::arch::aarch64::cpu::halt()
}

/// The boot CPU's half: wait for CPU 1's overflow report, say this stack, the
/// one below CPU 1's, came through, then overflow it too.
#[cfg(feature = "nonos-trap-proof-stack-overflow")]
pub(in crate::arch::aarch64::boot) fn overflow_after_cpu1() {
    const SPINS: u64 = 2_000_000_000;
    let mut spins = 0u64;
    while crate::arch::aarch64::exceptions::handlers::overflows_reported() == 0 && spins < SPINS {
        spins += 1;
        core::hint::spin_loop();
    }
    if spins < SPINS {
        crate::sys::serial::println(b"[TRAP-PROOF] cpu=1 stopped; the boot CPU's stack came through");
    } else {
        crate::sys::serial::println(b"[TRAP-PROOF] cpu=1 never stopped");
    }
    overflow_this_stack();
}

#[cfg(any(feature = "nonos-trap-proof-stack-overflow", feature = "nonos-trap-proof-thread-stack"))]
#[inline(never)]
#[allow(unconditional_recursion)]
fn descend(depth: u64) -> u64 {
    // A frame of a few hundred bytes the optimiser must keep, and a call
    // that is not in tail position, so each level holds stack.
    let mut pad = [0u8; 256];
    core::hint::black_box(&mut pad);
    let below = descend(core::hint::black_box(depth + 1));
    below + u64::from(core::hint::black_box(pad[0]))
}

/// Two thread stacks from the stack window: write to one and free it, show
/// its pages no longer translate, then recurse on the other until it runs
/// out, which only the window's guard and the vectors' check stop. Runs once
/// the frame allocator is up, from microkernel_main.
#[cfg(feature = "nonos-trap-proof-thread-stack")]
pub(crate) fn thread_stack_overflow() {
    use crate::arch::aarch64::mmu;
    use crate::sys::serial::Line;
    let (a, b) = match (mmu::alloc_thread_stack(), mmu::alloc_thread_stack()) {
        (Ok(a), Ok(b)) => (a, b),
        _ => {
            crate::sys::serial::println(b"[TRAP-PROOF] no thread stack");
            crate::arch::aarch64::cpu::halt()
        }
    };
    Line::new().str(b"[TRAP-PROOF] thread stacks a=").hex(a).str(b" b=").hex(b)
        .str(b" in use=").dec(mmu::thread_stacks_in_use() as u64).end();
    let low: *mut u64 = mmu::pointer::mapped(a - mmu::STACK_SIZE, 0);
    let high: *mut u64 = mmu::pointer::mapped(a - 8, 0);
    // SAFETY: the lowest and highest words of stack a, just mapped and
    // nobody's but this proof's.
    let (lo, hi) = unsafe {
        core::ptr::write_volatile(low, 0x5A5A);
        core::ptr::write_volatile(high, 0xA5A5);
        (core::ptr::read_volatile(low), core::ptr::read_volatile(high))
    };
    let freed = mmu::free_thread_stack(a).is_ok();
    Line::new().str(b"[TRAP-PROOF] stack a held ").hex(lo).str(b" ").hex(hi)
        .str(b"; freed=").dec(freed as u64)
        .str(b" translates=").dec((translates(a - mmu::STACK_SIZE) || translates(a - 8)) as u64)
        .str(b" in use=").dec(mmu::thread_stacks_in_use() as u64).end();
    // SAFETY: b is a thread stack this proof owns and nothing runs on.
    unsafe { super::stack::run_on(b, core::ptr::null(), on_thread_stack) };
}

#[cfg(feature = "nonos-trap-proof-thread-stack")]
extern "C" fn on_thread_stack(_: *const ()) -> ! {
    overflow_this_stack()
}

/// Whether a stage 1 EL1 read of `va` translates, by AT, which reports a
/// fault in PAR_EL1 rather than taking one.
#[cfg(feature = "nonos-trap-proof-thread-stack")]
fn translates(va: u64) -> bool {
    let par: u64;
    // SAFETY: AT and a read of PAR_EL1 change nothing but PAR_EL1.
    unsafe {
        core::arch::asm!("at s1e1r, {va}", "isb", "mrs {par}, par_el1", va = in(reg) va, par = out(reg) par,
            options(nostack, preserves_flags));
    }
    par & 1 == 0
}
