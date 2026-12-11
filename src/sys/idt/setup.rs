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

//! `setup`: fills the static early IDT with one naked `iretq` handler for
//! all 256 vectors and loads it, until the full IDT replaces it.

use super::types::{IdtPtr, IDT};

/// The one handler of the early table: IRETQ straight back. Naked, so no
/// prologue moves RSP before the IRETQ pops the frame the CPU pushed. A
/// vector that pushes an error code would return to that code as RIP; the
/// early table lives only until interrupts::init_idt replaces it, with
/// interrupts off throughout.
#[unsafe(naked)]
extern "C" fn default_handler() {
    core::arch::naked_asm!("iretq");
}

/// # Safety
/// The boot CPU, once, with interrupts off.
pub unsafe fn setup() {
    // SAFETY: the boot CPU with interrupts off (the contract of this fn) is the
    // only user of the static IDT, so writing its 256 gates through a raw
    // pointer races nothing; LIDT then reads the descriptor from a live
    // local and points IDTR at that static, which lives forever.
    unsafe {
        let handler = default_handler as *const () as u64;

        let idt_ptr = &raw mut IDT;
        for i in 0..256 {
            let entry = &mut (*idt_ptr)[i];
            entry.offset_low = (handler & 0xFFFF) as u16;
            entry.selector = 0x08;
            entry.ist = 0;
            entry.type_attr = 0x8E;
            entry.offset_mid = ((handler >> 16) & 0xFFFF) as u16;
            entry.offset_high = (handler >> 32) as u32;
            entry.zero = 0;
        }

        let ptr = IdtPtr { limit: 4095, base: (&raw const IDT) as u64 };

        core::arch::asm!("lidt [{0}]", in(reg) &ptr, options(nostack));
    }
}
