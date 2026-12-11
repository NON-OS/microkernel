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

//! Reads of the current stack pointer, link register and program counter.

use core::arch::asm;

pub fn read_sp() -> u64 {
    let sp: u64;
    // SAFETY: copies SP into a register; nothing is written.
    unsafe {
        asm!("mov {}, sp", out(reg) sp, options(nostack));
    }
    sp
}

pub fn read_lr() -> u64 {
    let lr: u64;
    // SAFETY: copies the link register into another; nothing is written.
    unsafe {
        asm!("mov {}, lr", out(reg) lr, options(nostack));
    }
    lr
}

pub fn read_pc() -> u64 {
    let pc: u64;
    // SAFETY: ADR computes the address of this instruction into a register.
    unsafe {
        asm!("adr {}, .", out(reg) pc, options(nostack));
    }
    pc
}
