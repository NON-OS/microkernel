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

//! WFE and SEV: waiting for an event and signalling one to the other cores.

use core::arch::asm;

pub fn wait_for_event() {
    // SAFETY: WFE only waits for an event or interrupt; it touches no memory and no register.
    unsafe {
        asm!("wfe", options(nomem, nostack));
    }
}

pub fn send_event() {
    // SAFETY: SEV only signals an event to the other cores; it touches no memory.
    unsafe {
        asm!("sev", options(nomem, nostack));
    }
}
