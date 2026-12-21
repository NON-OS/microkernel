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

//! The image of 16 MiB the ADR 0004 stage tests ask the installer to load
//! (capsule_attack stage_parent_kill.rs, load_flood.rs; capsule_spawn_proof
//! stage_kill.rs and the rest): its ELF is just under `OPEN_BYTES_MAX`, so
//! a load stages 4 096 frames, the most an open or spawn parent may. The
//! size is real: `PAD` is patterned bytes in a loaded read-only section,
//! not zeroes a linker could leave out of the file, and the code reads it,
//! so `--gc-sections` keeps it. It makes one call, MkExit, and holds
//! nothing but what a spawn asks: CoreExec, IPC and Memory.

#![no_std]
#![no_main]

/// MkExit, by its tag (src/syscall/abi/registry/mk.rs).
const MK_EXIT: u64 = u32::from_le_bytes(*b"MEXT") as u64;
/// The open bound less a page: the headers, the code, the dynamic section
/// and the section table take some 1.6 KiB more, so the file stays within
/// the bound and still reaches into its 4 096th page.
const PAD_BYTES: usize = 16 * 1024 * 1024 - 4096;

/// Patterned, not zero: a zeroed static goes to `.bss`, which takes no
/// room in the file.
static PAD: [u8; PAD_BYTES] = [0x5a; PAD_BYTES];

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
    // A read of the pad the optimiser cannot drop, so the linker keeps it.
    let last = core::hint::black_box(&PAD)[PAD_BYTES - 1];
    exit(u64::from(last != 0x5a))
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(1)
}
