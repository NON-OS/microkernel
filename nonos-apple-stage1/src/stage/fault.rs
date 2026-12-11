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

//! An exception taken by the booting core, said on the screen: which
//! vector, the step reached, and ESR, ELR, FAR and SPSR at EL2. A second
//! exception while saying it parks without drawing. Nothing is retried.

use core::arch::asm;
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use super::report::{status_now, video};
use crate::fbcon::{Console, CELL_H};

static mut FAULTED: bool = false;

// From the vectors, x0 the kind: turn the MMU and data cache off before
// anything touches the stack, so a fault the map caused still reaches the
// panel, then report with x1 the SCTLR_EL2 the fault was taken under.
core::arch::global_asm!(
    ".global stage1_fault_entry",
    "stage1_fault_entry:",
    "mrs x1, sctlr_el2",
    "bic x2, x1, #1",
    "bic x2, x2, #4",
    "msr sctlr_el2, x2",
    "isb",
    "b stage1_fault",
);

/// The row, in console cells, the report starts on: below the boot lines.
const FIRST_ROW: usize = 16;

fn el2(which: u8) -> u64 {
    let v: u64;
    // SAFETY: reading a syndrome or link register at EL2 has no effect.
    unsafe {
        match which {
            0 => asm!("mrs {}, esr_el2", out(reg) v, options(nomem, nostack)),
            1 => asm!("mrs {}, elr_el2", out(reg) v, options(nomem, nostack)),
            2 => asm!("mrs {}, far_el2", out(reg) v, options(nomem, nostack)),
            _ => asm!("mrs {}, spsr_el2", out(reg) v, options(nomem, nostack)),
        }
    }
    v
}

#[no_mangle]
extern "C" fn stage1_fault(kind: u64, sctlr: u64) -> ! {
    // SAFETY: only the booting core takes this path; a nested exception
    // finds the flag set and parks.
    let again = unsafe { read_volatile(addr_of!(FAULTED)) };
    if !again {
        // SAFETY: as above.
        unsafe { write_volatile(addr_of_mut!(FAULTED), true) };
        say(kind, sctlr);
    }
    loop {
        // SAFETY: waiting for an event changes no state.
        unsafe { asm!("wfe", options(nostack, preserves_flags)) };
    }
}

fn say(kind: u64, sctlr: u64) {
    let Some((base, width, height, stride, depth)) = video() else { return };
    let skip = FIRST_ROW * CELL_H * stride as usize;
    let Some(left) =
        (stride as usize).checked_mul(height as usize).and_then(|n| n.checked_sub(skip))
    else {
        return;
    };
    // SAFETY: the framebuffer iBoot handed over, `stride * height` bytes
    // from `base`, of which this is the part past the boot lines.
    let fb =
        unsafe { core::slice::from_raw_parts_mut((base as usize + skip) as *mut u32, left / 4) };
    let rows = height as usize - FIRST_ROW * CELL_H;
    let Some(mut c) = Console::new(fb, width as usize, rows, stride as usize, depth) else {
        return;
    };
    let names: [&[u8]; 4] = [b"synchronous", b"IRQ", b"FIQ", b"SError"];
    c.write(b"exception: ");
    c.write(names[(kind & 3) as usize]);
    c.write(b" at step ");
    c.dec(status_now());
    c.write(b"\nESR ");
    c.hex(el2(0));
    c.write(b"  ELR ");
    c.hex(el2(1));
    c.write(b"\nFAR ");
    c.hex(el2(2));
    c.write(b"  SPSR ");
    c.hex(el2(3));
    c.write(b"\nSCTLR at the fault ");
    c.hex(sctlr);
    c.write(b"\n");
    crate::cpu::clean(base + skip as u64, base + skip as u64 + c.drawn_bytes() as u64);
}
