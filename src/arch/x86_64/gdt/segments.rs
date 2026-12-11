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

use crate::arch::x86_64::gdt::constants::*;
use core::arch::asm;

/// # Safety
/// Must be called immediately after loading a new GDT.
#[inline]
pub(crate) unsafe fn reload_segments_internal() {
    // SAFETY: a GDT holding the kernel selectors was just loaded (this fn contract). The far
    // return reloads CS through a frame it pushes and pops itself; DS, ES and SS take the kernel
    // data selector and FS and GS the null one, whose bases the MSR writes set later.
    unsafe {
        asm!(
            "push {sel}",
            "lea {tmp}, [rip + 2f]",
            "push {tmp}",
            "retfq",
            "2:",
            sel = in(reg) SEL_KERNEL_CODE as u64,
            tmp = out(reg) _,
            options(preserves_flags)
        );

        asm!(
            "mov ds, {sel:x}",
            "mov es, {sel:x}",
            "mov ss, {sel:x}",
            sel = in(reg) SEL_KERNEL_DATA as u32,
            options(nomem, nostack, preserves_flags)
        );

        asm!(
            "xor eax, eax",
            "mov fs, ax",
            "mov gs, ax",
            out("eax") _,
            options(nomem, nostack)
        );
    }
}

/// # Safety
/// GDT must be loaded first.
pub unsafe fn reload_segments() {
    // SAFETY: the contract of this fn, the same as those of the internal one.
    unsafe {
        reload_segments_internal();
    }
}
