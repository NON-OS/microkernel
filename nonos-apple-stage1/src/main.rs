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

//! The NONOS first stage for Apple silicon.
//!
//! iBoot loads this image raw from the NONOS volume and enters it at EL2,
//! MMU off, 0x800 in, with its boot arguments in x0. The stage relocates
//! itself, reads the Apple device tree, starts every other core and parks
//! it on a spin table, writes the device tree the NONOS kernel reads, and
//! checks the kernel it carries as the UEFI loader would.
//! Nothing here has run on an Apple machine.

#![no_std]
#![no_main]

extern crate alloc;

mod admitted;
mod adt;
mod adt_dart;
mod adt_dart_types;
mod adt_lineage;
mod adt_mtp;
mod adt_node;
mod allocator;
mod boot_args;
mod carry;
mod cpu;
mod fbcon;
mod fdt_write;
mod handoff;
mod handoff_write;
mod heap;
mod kernel_check;
mod kernel_load;
mod kernel_load_elf;
mod kernel_load_place;
mod kernel_tree;
mod kernel_tree_dart;
mod kernel_tree_mtp;
mod kernel_tree_smc;
mod kernel_tree_wdt;
mod machine;
mod memory;
mod mmu;
mod ram_map;
mod relocate;
#[cfg(feature = "semihosting")]
mod semihosting;
// The slots of the boot area: read once the NVMe path lands of the stage (row 0).
#[allow(dead_code)]
mod slots;
mod stage;
mod start;
mod survey;
mod sys;

// The kernel checks of the UEFI loader, mounted as they are, so the stage
// reads the same image format, signs over the same message and proves the
// same attestation. image_format names itself `crate::image_format`.
#[allow(dead_code, unused_imports, clippy::op_ref)]
#[path = "../../nonos-bootloader/src/image_format/mod.rs"]
mod image_format;
#[path = "../../nonos-bootloader/src/kernel_verify/signature_message.rs"]
mod signature_message;
// Its path-only check exists only under the loader dev-attest feature,
// which the stage has not; proof_len is that of the loader, for its display, and
// the depth and epoch it re-exports are for the handoff policy of the loader.
#[allow(dead_code, unused_imports)]
#[path = "../../nonos-bootloader/src/kernel_verify/self_attest.rs"]
mod self_attest;
#[path = "../../nonos-bootloader/src/kernel_verify/self_attest_check.rs"]
mod self_attest_check;
// The rules of the loader for which kernels it places and how many bytes they
// take, and its reading of the arm64 Image header (kernel_load).
#[path = "../../nonos-bootloader/src/arch/aarch64/cpu/image_header.rs"]
mod image_header;
#[allow(dead_code)]
#[path = "../../nonos-bootloader/src/loader/core/exec/image_rules.rs"]
mod image_rules;

/// The keys the stage was built to trust (build.rs).
#[allow(dead_code)]
mod trust {
    include!(concat!(env!("OUT_DIR"), "/keys_generated.rs"));
}

/// The rollback floor this stage was built with (build.rs).
mod floor {
    include!(concat!(env!("OUT_DIR"), "/floor.rs"));
}

use core::arch::global_asm;
use core::panic::PanicInfo;

/// Cores the stage keeps a stack, a spin slot and a check-in for.
pub const CORES: usize = machine::MAX_CPUS;
/// The stack of each core in the stage. Only the booting core runs Rust, and
/// the kernel checks run on it: ML-DSA-65 verification keeps its matrix
/// on the stack. The deepest the checks were seen to reach is in the
/// README; this leaves several times that.
pub const STACK: usize = 256 * 1024;

global_asm!(
    r#"
    .section .vectors, "ax"
    .balign 2048
    .global _vectors
_vectors:
    /* Entry 0 is where a secondary core leaves reset (RVBAR); it is also
     * EL2's synchronous vector for SP_EL0, which the stage never uses. */
    b       stage1_secondary
    .rept 15
    .balign 0x80
    b       stage1_park
    .endr
    .balign 0x80

    .section .text.entry, "ax"
    .global _start
_start:
    /* The booting core: x0 the boot arguments, the image wherever it is. */
    mov     x19, x0
    adr     x20, _vectors
    msr     daifset, #0xf
    adrp    x1, STAGE1_STACKS
    add     x1, x1, :lo12:STAGE1_STACKS
    mov     x2, #{stack}
    add     sp, x1, x2
    msr     vbar_el2, x20
    isb
    adrp    x0, __rela_start
    add     x0, x0, :lo12:__rela_start
    adrp    x1, __rela_end
    add     x1, x1, :lo12:__rela_end
    mov     x2, x20
    adrp    x3, __load_end
    add     x3, x3, :lo12:__load_end
    sub     x3, x3, x20
    bl      stage1_relocate
    cbnz    x0, stage1_park
    adrp    x0, __bss_start
    add     x0, x0, :lo12:__bss_start
    adrp    x1, __bss_end
    add     x1, x1, :lo12:__bss_end
1:  cmp     x0, x1
    b.hs    2f
    str     xzr, [x0], #8
    b       1b
2:  mov     x0, x19
    mov     x1, x20
    bl      stage1_main
    b       stage1_park

    /* A secondary core: find its index by MPIDR in the table the booting
     * core filled, say it is up, then wait on its spin slot until the kernel
     * writes an entry there. A core the table does not hold parks. */
    .global stage1_secondary
stage1_secondary:
    msr     daifset, #0xf
    mrs     x0, mpidr_el1
    and     x0, x0, #0xffffff
    adrp    x1, STAGE1_MPIDRS
    add     x1, x1, :lo12:STAGE1_MPIDRS
    mov     x2, #0
3:  ldr     x3, [x1, x2, lsl #3]
    cmp     x3, x0
    b.eq    4f
    add     x2, x2, #1
    cmp     x2, #{cores}
    b.lo    3b
    b       stage1_park
4:  adrp    x4, STAGE1_CHECKIN
    add     x4, x4, :lo12:STAGE1_CHECKIN
    mov     x5, #1
    str     x5, [x4, x2, lsl #3]
    dsb     sy
    sev
    adrp    x4, STAGE1_SPIN
    add     x4, x4, :lo12:STAGE1_SPIN
    add     x4, x4, x2, lsl #3
5:  wfe
    ldr     x5, [x4]
    cbz     x5, 5b
    mov     x0, #0
    br      x5

    .global stage1_park
stage1_park:
    msr     daifset, #0xf
6:  wfe
    b       6b
"#,
    stack = const STACK,
    cores = const CORES,
);

/// The stack of the booting core. Secondary cores need none: they only spin.
#[no_mangle]
pub static mut STAGE1_STACKS: [[u8; STACK]; 1] = [[0; STACK]; 1];
/// The MPIDR affinity of each core, by its place in the list of the machine.
#[no_mangle]
static mut STAGE1_MPIDRS: [u64; CORES] = [u64::MAX; CORES];
/// Set by each secondary as it reaches its spin slot.
#[no_mangle]
static mut STAGE1_CHECKIN: [u64; CORES] = [0; CORES];
/// The spin table the tree names of the kernel: core `i` waits on slot `i`.
#[no_mangle]
static mut STAGE1_SPIN: [u64; CORES] = [0; CORES];

/// The call of the entry code, before any other Rust: write every relocation.
/// 0, or the `Refused` value the entry code parks on.
///
/// # Safety
/// The booting core, MMU off, before anything reads the data of the image; the
/// arguments are the linker symbols as the entry code found them.
#[no_mangle]
unsafe extern "C" fn stage1_relocate(
    start: *const relocate::Rela,
    end: *const relocate::Rela,
    base: u64,
    len: u64,
) -> u64 {
    let count = (end as usize - start as usize) / core::mem::size_of::<relocate::Rela>();
    // SAFETY: the linker put `count` entries between the two symbols.
    let relas = unsafe { core::slice::from_raw_parts(start, count) };
    if let Err(refused) = relocate::check(relas, base, len) {
        return refused as u64;
    }
    for r in relas {
        let place = (base + r.offset) as *mut u64;
        // SAFETY: `check` proved the place inside the loaded image and
        // aligned; nothing reads the data of the image yet.
        unsafe { core::ptr::write_volatile(place, relocate::value(r, base)) };
    }
    0
}

/// The booting core, relocated, on its stack, with `.bss` cleared.
#[no_mangle]
extern "C" fn stage1_main(boot_args: u64, base: u64) -> ! {
    stage::run(boot_args, base)
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        // SAFETY: waiting for an event changes no state.
        unsafe { core::arch::asm!("wfe") };
    }
}
