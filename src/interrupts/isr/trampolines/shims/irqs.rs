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

//! Interrupt vectors whose handlers take no frame. The trampoline still
//! builds and passes one, keeping every vector on the same ABI; it is read
//! only for the way back to user.

use super::leave;
use crate::interrupts::handlers;
use x86_64::structures::idt::InterruptStackFrame;

#[no_mangle]
extern "C" fn nonos_trap_keyboard(f: *const InterruptStackFrame) {
    handlers::keyboard();
    leave(f);
}

#[no_mangle]
extern "C" fn nonos_trap_mouse(f: *const InterruptStackFrame) {
    handlers::mouse();
    leave(f);
}

#[no_mangle]
extern "C" fn nonos_trap_int80(f: *const InterruptStackFrame) {
    handlers::syscall();
    leave(f);
}
