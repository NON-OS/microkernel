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

//! `hlt`, `pause` and `halt_loop`, which disables interrupts and halts
//! forever; `cli` and `sti` are re-exported from `interrupt::irq_flag`.

use core::arch::asm;

pub use crate::arch::x86_64::interrupt::irq_flag::{cli, sti};

#[inline]
pub fn hlt() {
    // SAFETY: HLT only waits for an interrupt; it writes no memory.
    unsafe {
        asm!("hlt", options(nomem, nostack, preserves_flags));
    }
}

#[inline]
pub fn pause() {
    // SAFETY: PAUSE is a spin-wait hint with no architectural effect.
    unsafe {
        asm!("pause", options(nomem, nostack, preserves_flags));
    }
}

pub fn halt_loop() -> ! {
    loop {
        cli();
        hlt();
    }
}
