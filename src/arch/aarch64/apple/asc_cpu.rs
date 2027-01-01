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

//! The CPU of a coprocessor whose firmware the boot loader loaded and did
//! not start, as it leaves MTP: started here, and halted again before the
//! memory it was given is taken back. One found running is left alone.
//!
//! The run bit and its register are those of AsahiLinux/linux at
//! 8488d50bbc52, drivers/soc/apple/rtkit-helper.c, which starts the MTP of the
//! M2 by it. The outbox bit, and the two bits cleared at a halt one after the
//! other, are observations of macOS 26.7.3 (25G342) on the M5. Pure over
//! `CpuRegs`; `asc_cpu_window.rs` is where it meets the machine.

/// A register of the ASC window. Only this file makes one, each aligned and
/// inside CPU_WINDOW_LEN, so a window may read and write any it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuReg(u64);

impl CpuReg {
    pub const fn offset(self) -> u64 {
        self.0
    }
}

pub const CPU_CONTROL: CpuReg = CpuReg(0x44);
pub const CPU_STATUS: CpuReg = CpuReg(0x48);
/// The control register of the FIFO from the coprocessor, in its mailbox
/// (asc_mailbox.rs, I2A_CONTROL).
pub const OUTBOX_CONTROL: CpuReg = CpuReg(0x8000 + 0x114);
/// The least window: through the last of them.
pub const CPU_WINDOW_LEN: u64 = OUTBOX_CONTROL.0 + 4;

pub const CPU_RUN: u32 = 1 << 4;
/// Cleared after CPU_RUN at a halt.
pub const CPU_RUN_LATE: u32 = 1 << 5;
pub const OUTBOX_ON: u32 = 1;

pub trait CpuRegs {
    fn read(&self, r: CpuReg) -> u32;
    fn write(&self, r: CpuReg, value: u32);
    /// Everything written before it is seen before any later write.
    fn barrier(&self);
}

/// What the control and the status register read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub control: u32,
    pub status: u32,
}

/// Every bit set: nothing answers at the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Silent;

pub struct Cpu<C: CpuRegs> {
    regs: C,
    /// It was halted and this started it, so this halts it.
    ours: bool,
    found: Words,
    /// As it stood when it was given up.
    left: Option<Words>,
}

impl<C: CpuRegs> Cpu<C> {
    /// Its IOMMU stream must be attached: from here on it may reach memory.
    pub fn start(regs: C) -> Result<Self, Silent> {
        let found = words(&regs);
        let control = found.control;
        if control == u32::MAX {
            return Err(Silent);
        }
        let ours = control & CPU_RUN == 0;
        if ours {
            regs.write(OUTBOX_CONTROL, regs.read(OUTBOX_CONTROL) | OUTBOX_ON);
            regs.barrier();
            regs.write(CPU_CONTROL, control | CPU_RUN);
        }
        Ok(Cpu { regs, ours, found, left: None })
    }

    /// Started here: its firmware says hello of itself, unasked.
    pub fn started_here(&self) -> bool {
        self.ours
    }

    /// As it was found, and as it stood when `halt` was first called or, not
    /// halted, stands now.
    pub fn found_and_left(&self) -> (Words, Words) {
        (self.found, self.left.unwrap_or_else(|| words(&self.regs)))
    }

    /// Halt it, once, if it was started here.
    pub fn halt(&mut self) {
        self.left.get_or_insert_with(|| words(&self.regs));
        if core::mem::take(&mut self.ours) {
            for bit in [CPU_RUN, CPU_RUN_LATE] {
                self.regs.write(CPU_CONTROL, self.regs.read(CPU_CONTROL) & !bit);
            }
            self.regs.barrier();
        }
    }
}

fn words<C: CpuRegs>(regs: &C) -> Words {
    Words { control: regs.read(CPU_CONTROL), status: regs.read(CPU_STATUS) }
}
