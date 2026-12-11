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

//! 8259 PIC setup: `init` snapshots firmware masks, remaps both PICs, masks
//! every line and routes legacy IRQs to the APIC via the IMCR;
//! `init_default` uses offsets 0x20/0x28, `disable_hard` masks all for good.

use core::sync::atomic::Ordering;

use super::constants::*;
use super::error::{PicError, PicResult};
use super::io::*;
use super::mask::mask_all_internal;
use super::state::*;
use crate::memory::proof::{self, CapTag};

/// # Safety
/// Once, at boot, with interrupts off, and with IDT vectors installed for
/// `master_offset..+8` and `slave_offset..+8`.
pub unsafe fn init(master_offset: u8, slave_offset: u8) -> PicResult<()> {
    // SAFETY: the 8259 ports are those of this driver, and the ICW sequence below
    // is the one the 8259 takes after ICW1. ICW1 clears the mask, but
    // interrupts are off (this fn contract), so nothing is taken before
    // mask_all_internal masks every line again. The IMCR write routes
    // legacy interrupts to the APIC. None of it touches memory.
    unsafe {
        if INITIALIZED.swap(true, Ordering::SeqCst) {
            return Err(PicError::AlreadyInitialized);
        }

        let m1 = inb(PIC1_DATA);
        let m2 = inb(PIC2_DATA);
        MASK_SNAPSHOT.call_once(|| (m1, m2));

        outb(PIC1_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC2_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();

        outb(PIC1_DATA, master_offset);
        io_wait();
        outb(PIC2_DATA, slave_offset);
        io_wait();

        outb(PIC1_DATA, 1 << CASCADE_IRQ);
        io_wait();
        outb(PIC2_DATA, CASCADE_IRQ);
        io_wait();

        outb(PIC1_DATA, ICW4_8086);
        io_wait();
        outb(PIC2_DATA, ICW4_8086);
        io_wait();

        mask_all_internal();

        outb(PIC1_CMD, OCW3_READ_IRR);
        outb(PIC2_CMD, OCW3_READ_IRR);

        try_route_imcr_to_apic();

        proof::audit_phys_alloc(
            0x8259_0000,
            ((master_offset as u64) << 8) | slave_offset as u64,
            CapTag::KERNEL,
        );

        Ok(())
    }
}

/// # Safety
/// As init, for vectors 0x20..0x30.
pub unsafe fn init_default() -> PicResult<()> {
    // SAFETY: the contract of the init, with the default offsets.
    unsafe { init(0x20, 0x28) }
}

pub fn disable_hard() {
    if DISABLED.swap(true, Ordering::SeqCst) {
        return;
    }

    // SAFETY: masking every line and selecting the IRR for reads only stop
    // the 8259 raising interrupts; the ports are those of this driver.
    unsafe {
        mask_all_internal();
        outb(PIC1_CMD, OCW3_READ_IRR);
        outb(PIC2_CMD, OCW3_READ_IRR);
    }

    proof::audit_phys_alloc(0x8259_0001, 0, CapTag::KERNEL);
}

/// # Safety
/// At boot, with interrupts off: legacy lines move to the APIC.
unsafe fn try_route_imcr_to_apic() {
    // SAFETY: 0x22/0x23 are the IMCR index and data ports; on a machine
    // without one the writes go nowhere. Neither touches memory.
    unsafe {
        outb(IMCR_INDEX, IMCR_SEL);
        outb(IMCR_DATA, IMCR_ROUTE_APIC);
        proof::audit_phys_alloc(0x1000_0006, 1, CapTag::KERNEL);
    }
}
