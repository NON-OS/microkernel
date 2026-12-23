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

//! `stranded`: the end of a power-off the firmware did not carry out. Past
//! the wipe, so it takes no lock it would wait for, allocates nothing and
//! formats nothing beyond a fixed buffer.

use super::last_words::{Wiped, SAFE};
use crate::sys::boot_log::{panic_note, show_notice};
use crate::sys::serial::{println, Line};

/// Say why the machine is still on and that it is safe to switch off, on
/// serial and on the panel, then park this CPU, the last one running.
pub(super) fn stranded(why: &[u8], wiped: Wiped) -> ! {
    println(why);
    Line::new().str(b"[POWER] ").str(SAFE).str(b" ").str(wiped.words()).end();
    match wiped {
        // The panel shows the panic: the note goes under it.
        Wiped::HeapOnly => panic_note(SAFE),
        Wiped::Whole | Wiped::Partly => show_notice(SAFE, &[wiped.words()]),
    }
    crate::arch::halt_loop()
}
