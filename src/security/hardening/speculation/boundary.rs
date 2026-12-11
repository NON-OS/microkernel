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

//! Crossing the privilege boundary.
//!
//! aarch64 has nothing to do here: its entry work runs in the EL0 vectors
//! before any indirect branch (`SPECTRE_FROM_EL0`), and SCTLR_EL1.DSSBS
//! makes every exception entry clear PSTATE.SSBS. A call from Rust would
//! come too late for the first and repeat the second.

/// Entering the kernel from user code.
#[inline]
pub fn kernel_entry() {
    #[cfg(target_arch = "x86_64")]
    super::super::spectre_mitigations::kernel_entry_mitigations();
}

/// The entry mitigations for a trap or interrupt taken from user code.
/// Called by every assembly trampoline and the shared interrupt body,
/// only when the saved CS is ring 3, before the Rust handler runs and
/// before any indirect branch it takes.
#[cfg(target_arch = "x86_64")]
#[no_mangle]
extern "C" fn nonos_user_entry_spec() {
    kernel_entry();
}

/// Entering the kernel through a Rust interrupt gate, which runs on whatever
/// the interrupted code left behind. `cs` is the code segment the CPU pushed
/// in the gate frame; its low two bits are the privilege level it came from.
/// From ring 3 the gate takes the same entry work as a syscall, before the
/// handler makes its first indirect branch or return. From ring 0 the
/// predictors were already those of the kernel, so nothing is done.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub fn gate_entry(cs: u64) {
    if cs & 3 == 3 {
        kernel_entry();
    }
}

/// Returning to user code.
#[inline]
pub fn kernel_exit() {
    #[cfg(target_arch = "x86_64")]
    super::super::spectre_mitigations::kernel_exit_mitigations();
}
