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

//! Return to EL0 from a `SavedUser`: checks the kernel stack and that SPSR
//! names EL0t, then hands it to the `aarch64_resume_user` assembly routine.

use super::types::SavedUser;

extern "C" {
    fn aarch64_resume_user(saved: *const SavedUser) -> !;
}

#[derive(Debug, Clone, Copy)]
pub enum ResumeError {
    NoKernelStack,
    NotFromEl0,
}

/// Returns to EL0 with the registers `saved` holds.
///
/// # Safety
/// As enter_user: the address space of the thread is loaded and `saved.kernel_sp`
/// is its kernel stack top, for the traps that come back.
pub unsafe fn resume_user(saved: &SavedUser) -> Result<core::convert::Infallible, ResumeError> {
    if saved.kernel_sp == 0 {
        return Err(ResumeError::NoKernelStack);
    }
    if (saved.spsr_el1 & 0xf) != 0 {
        return Err(ResumeError::NotFromEl0);
    }
    // SAFETY: the saved state returns to EL0 with a kernel stack set (checked
    // above). The caller supplies the address space and stack. The entry routine reads
    // `saved` and does not return.
    unsafe { aarch64_resume_user(saved as *const _) }
}
