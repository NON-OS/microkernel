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

//! The mouse IRQ handler: the microkernel consumes no events here, so it
//! counts the IRQ and sends EOI to the APIC or to PIC line 12.

use crate::interrupts::apic;
use crate::interrupts::pic;
use crate::interrupts::stats;

const MOUSE_IRQ_LINE: u8 = 12;

pub fn handle() {
    // `crate::input::mouse` is part of the legacy HID tree. The IDT
    // entry at `VECTOR_MOUSE` still needs a real symbol, but the
    // microkernel does not consume mouse events on the trusted path.

    stats::increment_mouse();

    send_eoi();
}

fn send_eoi() {
    if apic::is_enabled() {
        apic::send_eoi();
    } else {
        pic::send_eoi(MOUSE_IRQ_LINE);
    }
}
