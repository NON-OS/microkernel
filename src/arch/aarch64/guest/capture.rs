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

//! The register file of a guest whose `svc` trapped, from the exception
//! frame vectors.S saved for it.

use super::SavedUser;
use crate::arch::aarch64::exceptions::frame::ExceptionFrame;

/// The frame an exception from EL0 leaves on the kernel stack.
pub type EntryFrame = ExceptionFrame;

/// The whole user register file of the guest whose syscall left `f`. The
/// kernel stack is left zero: `resume` takes the thread.
pub fn capture(f: &EntryFrame) -> SavedUser {
    let gprs = [
        f.x0, f.x1, f.x2, f.x3, f.x4, f.x5, f.x6, f.x7, f.x8, f.x9, f.x10, f.x11, f.x12, f.x13,
        f.x14, f.x15, f.x16, f.x17, f.x18, f.x19, f.x20, f.x21, f.x22, f.x23, f.x24, f.x25, f.x26,
        f.x27, f.x28, f.x29, f.x30,
    ];
    SavedUser { gprs, sp_el0: f.sp, elr_el1: f.elr, spsr_el1: f.spsr, kernel_sp: 0 }
}
