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

//! The console UART base: QEMU virt 16550 until `init_uart` records the
//! those of device tree, with `set_uart_base` and `uart_base`.

use core::sync::atomic::{AtomicU64, Ordering};

/// QEMU virt 16550 until init_uart records those of the device tree.
static UART_BASE: AtomicU64 = AtomicU64::new(0x1000_0000);

/// # Safety
/// `base` is a the register window of 16550, reachable as device memory for the
/// kernel life.
pub(in crate::arch::riscv64::uart) unsafe fn set_uart_base(base: u64) {
    UART_BASE.store(base, Ordering::Release);
}

pub fn uart_base() -> u64 {
    UART_BASE.load(Ordering::Acquire)
}
