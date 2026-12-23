// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

// Architecture-neutral seam over the CR3 write. The actual `mov
// cr3` lives at the arch boundary (`arch::x86_64::paging::load_cr3`);
// this shim is what `handoff::exit::orchestrate` calls so the
// orchestration code stays free of inline asm.

use crate::arch::x86_64::paging::{enable_nxe, enforce_read_only, load_cr3};

/// # Safety
/// As `arch::x86_64::paging::load_cr3`: a PML4 that maps the code now
/// running and its stack, boot services exited.
pub unsafe fn switch_to_kernel_pml4(pml4_phys: u64) {
    // The PML4 carries NX bits (directmap, kernel data). With EFER.NXE
    // clear those are reserved bits and the first access through them
    // triple-faults; firmware is not guaranteed to have set it.
    enable_nxe();
    // SAFETY: the contract of this fn, which is that of load_cr3.
    unsafe { load_cr3(pml4_phys) };
    enforce_read_only();
}
