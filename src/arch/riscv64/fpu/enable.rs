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

//! `sstatus.FS` control: turn the FP unit on in Initial state, off, or mark
//! its state Dirty.

use core::arch::asm;

use crate::arch::riscv64::cpu::csr::{SSTATUS_FS_DIRTY, SSTATUS_FS_INITIAL, SSTATUS_FS_MASK};

pub fn enable_initial() {
    set_fs(SSTATUS_FS_INITIAL);
}

pub fn disable() {
    set_fs(0);
}

pub fn mark_dirty() {
    set_fs(SSTATUS_FS_DIRTY);
}

fn set_fs(fs_bits: usize) {
    let mut sstatus: usize;
    // SAFETY: a CSRR of sstatus, readable in S-mode; the read changes no state.
    unsafe {
        asm!("csrr {}, sstatus", out(reg) sstatus, options(nomem, nostack));
    }
    sstatus = (sstatus & !SSTATUS_FS_MASK) | fs_bits;
    // SAFETY: an S-mode write of sstatus that changes only FS, the
    // floating-point state field: whether FP instructions trap and whether
    // the state counts as dirty. No mapping or interrupt state changes.
    unsafe {
        asm!("csrw sstatus, {}", in(reg) sstatus, options(nomem, nostack));
    }
}
