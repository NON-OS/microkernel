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

//! Per-line PIC masking: `mask` and `unmask` read, change and write one
//! 8259 OCW1 mask for an IRQ 0 to 15 and update the cached mask.

use super::constants::*;
use super::error::{PicError, PicResult};
use super::io::*;
use super::state::*;
use core::sync::atomic::Ordering;

pub fn mask(irq: u8) -> PicResult<()> {
    if irq > MAX_IRQ {
        return Err(PicError::InvalidIrq);
    }
    // SAFETY: a read and write of the mask register of one 8259 (OCW1) that only
    // sets the bit of the line, so it only stops that line; no memory touched.
    unsafe {
        if irq < 8 {
            let current = inb(PIC1_DATA);
            let new_mask = current | (1 << irq);
            outb(PIC1_DATA, new_mask);
            MASTER_MASK.store(new_mask, Ordering::Release);
        } else {
            let bit = irq - 8;
            let current = inb(PIC2_DATA);
            let new_mask = current | (1 << bit);
            outb(PIC2_DATA, new_mask);
            SLAVE_MASK.store(new_mask, Ordering::Release);
        }
    }
    Ok(())
}

pub fn unmask(irq: u8) -> PicResult<()> {
    if irq > MAX_IRQ {
        return Err(PicError::InvalidIrq);
    }
    // SAFETY: OCW1 writes that clear the bit of the line (and those of the cascade, for
    // a slave line): every vector the PIC raises has a gate in the IDT, so
    // an unmasked line lands in a handler. No memory touched.
    unsafe {
        if irq < 8 {
            let current = inb(PIC1_DATA);
            let new_mask = current & !(1 << irq);
            outb(PIC1_DATA, new_mask);
            MASTER_MASK.store(new_mask, Ordering::Release);
        } else {
            let bit = irq - 8;
            let current = inb(PIC2_DATA);
            let new_mask = current & !(1 << bit);
            outb(PIC2_DATA, new_mask);
            SLAVE_MASK.store(new_mask, Ordering::Release);
            let master = inb(PIC1_DATA);
            if (master & (1 << CASCADE_IRQ)) != 0 {
                outb(PIC1_DATA, master & !(1 << CASCADE_IRQ));
            }
        }
    }
    Ok(())
}
