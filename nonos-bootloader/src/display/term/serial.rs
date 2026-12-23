// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The serial mirror: lines of the boot screens written to COM1 as UTF-8, so
//! a machine with no display, or one watched over a serial cable, shows the
//! menu, the checks and a refusal. Only x86 has a fixed port for it
//! (arch/x86_64/cpu/ports.rs); elsewhere the lines go nowhere.

use crate::display::tui::text::Sink;

pub struct Serial;

impl Sink for Serial {
    fn line(&mut self, s: &[u8]) {
        for &b in s {
            /* Loader strings are Latin-1: a byte above 0x7F is its code point,
             * two bytes in UTF-8. */
            if b < 0x80 {
                out(b);
            } else {
                out(0xC0 | (b >> 6));
                out(0x80 | (b & 0x3F));
            }
        }
        out(b'\r');
        out(b'\n');
    }
}

/// Whether this machine has the port the mirror writes to.
pub const PRESENT: bool = cfg!(target_arch = "x86_64");

fn out(b: u8) {
    crate::arch::cpu::console_byte(b);
}
