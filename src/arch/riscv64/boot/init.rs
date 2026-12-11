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

//! `init`: riscv64 boot bring-up in order, UART, CPU, trap vector, MMU,
//! PLIC, timer and time anchor, then secondary harts; stops on failure.

use super::info::BootInfo;
use crate::arch::riscv64::{cpu, interrupts, mmu, plic, security, timer, uart};

pub fn init(boot_info: &BootInfo) {
    // SAFETY: the 16550 the device tree names, as the boot path recorded it.
    unsafe { uart::init_uart(boot_info.uart_base) };
    cpu::init_cpu();
    interrupts::install_stvec();
    security::init_all();
    mmu::init_mmu(boot_info);
    // SAFETY: the PLIC base the device tree names, reachable as device memory
    // in the address space init_mmu just built.
    if boot_info.plic_base != 0 && unsafe { plic::init_plic(boot_info.plic_base) }.is_err() {
        stop(b"[NONOS] riscv64: the PLIC did not start; stopping");
    }
    if timer::init_timer().is_err() {
        stop(b"[NONOS] riscv64: the timer did not start; stopping");
    }
    // Once the timebase is latched, as the start_clock of aarch64 does: elapsed
    // time is measured from here, at the rate of the device tree.
    crate::time::anchor();
    if boot_info.hart_count > 1 {
        super::multicore::start_secondary_harts(boot_info);
    }
}

/// A boot step failed: say which on the console, then stop this hart.
fn stop(why: &[u8]) -> ! {
    crate::sys::serial::println(why);
    crate::arch::halt_loop()
}
