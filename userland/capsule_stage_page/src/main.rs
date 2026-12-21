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

//! The image of one page the ADR 0004 stage tests ask the installer to
//! load (capsule_attack stage_rate.rs, stage_tail.rs, served_alias_load.rs):
//! its whole ELF fits in 4 096 bytes, so a load stages one frame and many
//! fit in a second under the read budget of the installer. It makes one
//! call, MkExit, and holds nothing but what a spawn asks: CoreExec, IPC
//! and Memory. No library: the call is made here, so nothing grows it.

#![no_std]
#![no_main]

/// MkExit, by its tag (src/syscall/abi/registry/mk.rs).
const MK_EXIT: u64 = u32::from_le_bytes(*b"MEXT") as u64;

fn exit(code: u64) -> ! {
    loop {
        // SAFETY: the NONOS syscall ABI of each architecture, as raw.rs of
        // capsule_spawn_proof makes it: x86_64 syscall (number in rax, first
        // argument in rdi, rcx and r11 clobbered), aarch64 svc #0 (x8, x0)
        // and riscv64 ecall (a7, a0). MkExit takes no memory and does not
        // return; the loop is never taken twice.
        unsafe {
            #[cfg(target_arch = "x86_64")]
            core::arch::asm!("syscall", inlateout("rax") MK_EXIT => _, in("rdi") code,
                lateout("rcx") _, lateout("r11") _, options(nostack));
            #[cfg(target_arch = "aarch64")]
            core::arch::asm!("svc #0", inlateout("x0") code => _, in("x8") MK_EXIT, options(nostack));
            #[cfg(target_arch = "riscv64")]
            core::arch::asm!("ecall", inlateout("a0") code => _, in("a7") MK_EXIT, options(nostack));
        }
    }
}

/// # Safety
/// The kernel enters here once, on a fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    exit(0)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(1)
}
