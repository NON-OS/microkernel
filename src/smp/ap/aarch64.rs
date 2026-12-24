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

//! The part of an aarch64 secondary in the scheduler: the idle loop of the
//! x86_64 APs, entered once the boot CPU has said what running user code
//! takes. Its bring-up is the arch layer's (arch/aarch64/boot/multicore).

mod idle;
mod idle_steps;
#[path = "user_setup_aarch64.rs"]
mod user_setup;

/// Where a secondary goes once it has checked in. The boot CPU releases it
/// long before there is a run queue, and publishes its record (`start_aps`)
/// after; an image that keeps one CPU for processes never does.
pub fn run_secondary(cpu: usize) -> ! {
    while !user_setup::settled(cpu) {
        crate::arch::idle_cpu();
    }
    idle::ap_idle_loop(cpu as u32)
}
