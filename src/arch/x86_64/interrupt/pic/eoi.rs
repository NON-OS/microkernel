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

//! 8259 end-of-interrupt: `eoi` ends the in-service interrupt on the slave
//! for IRQs 8 to 15, then on the master.

use super::constants::*;
use super::io::*;

/// Writes OCW2 `ocw` to the master (or, with `slave`, those of the slave)
/// command port.
#[inline]
fn ocw2(slave: bool, ocw: u8) {
    let port = if slave { PIC2_CMD } else { PIC1_CMD };
    // SAFETY: 0x20 and 0xA0 are the 8259 command ports, owned by this
    // driver; an OCW2 only ends or rotates an in-service interrupt and
    // touches no memory.
    unsafe { outb(port, ocw) }
}

#[inline]
pub fn eoi(irq: u8) {
    if irq >= 8 {
        ocw2(true, OCW2_EOI);
    }
    ocw2(false, OCW2_EOI);
}
