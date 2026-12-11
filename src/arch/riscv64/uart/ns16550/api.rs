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

//! Console calls on the recorded 16550: `init_uart` (115200 baud), `putc`,
//! `puts` and `getc`; init failure halts the hart.

use super::super::state;
use super::device::Ns16550;

fn current() -> Ns16550 {
    Ns16550::new(state::uart_base())
}

/// # Safety
/// `base` is the register window of the 16550 as the device tree gives it,
/// reachable as device memory for the life of the kernel.
pub unsafe fn init_uart(base: u64) {
    // SAFETY: the contract of this fn, passed on.
    unsafe { state::set_uart_base(base) };
    if Ns16550::new(base).init(115200, 1_843_200).is_err() {
        crate::arch::riscv64::cpu::halt();
    }
}

pub fn putc(c: char) {
    current().putc(c as u8);
}

pub fn puts(s: &[u8]) {
    current().puts(s);
}

pub fn getc() -> Option<u8> {
    current().getc()
}
