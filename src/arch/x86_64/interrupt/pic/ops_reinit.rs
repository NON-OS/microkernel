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

//! `restore_saved_masks` puts back the masks firmware left at init, and
//! `reinit_with_icw4` reruns the ICW sequence with new ICW4 values while
//! keeping the current masks.

use super::constants::*;
use super::error::{PicError, PicResult};
use super::io::{inb, io_wait, outb};
use super::state::*;
use crate::memory::proof::{self, CapTag};
use core::sync::atomic::Ordering;

/// # Safety
/// Every line the saved masks leave open has its handler installed.
pub unsafe fn restore_saved_masks() -> PicResult<()> {
    // SAFETY: OCW1 writes of the masks firmware left (this fn contract
    // covers the lines they open); no memory touched.
    unsafe {
        if let Some((m1, m2)) = MASK_SNAPSHOT.get() {
            outb(PIC1_DATA, *m1);
            outb(PIC2_DATA, *m2);
            MASTER_MASK.store(*m1, Ordering::Release);
            SLAVE_MASK.store(*m2, Ordering::Release);
            proof::audit_phys_alloc(0x8259_0006, ((*m1 as u64) << 8) | *m2 as u64, CapTag::KERNEL);
            Ok(())
        } else {
            Err(PicError::NotInitialized)
        }
    }
}

/// # Safety
/// Interrupts off, and vectors `off1..+8`, `off2..+8` have gates.
pub(super) unsafe fn reinit_with_icw4(off1: u8, off2: u8, icw4_master: u8, icw4_slave: u8) {
    // SAFETY: the ICW1-4 sequence the 8259 takes, then the masks read first
    // are put back; interrupts are off (this fn contract), so nothing is
    // taken while ICW1 has the mask cleared. No memory touched.
    unsafe {
        let m1 = inb(PIC1_DATA);
        let m2 = inb(PIC2_DATA);
        outb(PIC1_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC2_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC1_DATA, off1);
        io_wait();
        outb(PIC2_DATA, off2);
        io_wait();
        outb(PIC1_DATA, 1 << CASCADE_IRQ);
        io_wait();
        outb(PIC2_DATA, CASCADE_IRQ);
        io_wait();
        outb(PIC1_DATA, icw4_master);
        io_wait();
        outb(PIC2_DATA, icw4_slave);
        io_wait();
        outb(PIC1_DATA, m1);
        outb(PIC2_DATA, m2);
        proof::audit_phys_alloc(
            0x8259_0007,
            ((off1 as u64) << 24)
                | ((off2 as u64) << 16)
                | ((icw4_master as u64) << 8)
                | icw4_slave as u64,
            CapTag::KERNEL,
        );
    }
}
