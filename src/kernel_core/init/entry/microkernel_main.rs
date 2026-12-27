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

//! `microkernel_main`: applies the install and loader refusals, holds the
//! on-screen boot log briefly, creates the init process with its address
//! space and kernel stack, and enters userspace through `run_init` on that
//! stack.

use crate::memory::paging::manager::api::create_address_space;
use crate::process::core::{create_process, Priority, ProcessState, CURRENT_PID};
use crate::sys::{boot_log, clock};
use core::sync::atomic::Ordering;

pub fn microkernel_main() -> ! {
    crate::sys::bench::mark(b"microkernel_main_start");
    #[cfg(all(target_arch = "aarch64", feature = "nonos-trap-proof-thread-stack"))]
    crate::arch::aarch64::boot::thread_stack_overflow();
    super::install_refusal::refuse_install_without_installer();
    super::loader_refusal::refuse_unchecked_loader(
        crate::security::boot::loader_check::check_bootloader(),
    );
    super::loader_refusal::refuse_unproven_kernel();
    // bring-up diagnostics silenced:
    // log_acpi_touchpad_onscreen();
    // crate::hardware::broker::device_census();
    // The hold keeps the on-screen log readable before userspace paints over
    // it. Only a bring-up build draws one; every other boot spun 2.5 s here
    // holding nothing (NKA-2026-164).
    if boot_log::on_screen() {
        boot_log::ok("NONOS", "boot log held; starting userspace");
        let start = clock::uptime_ms();
        let mut guard: u64 = 0;
        while clock::uptime_ms().wrapping_sub(start) < 2500 {
            core::hint::spin_loop();
            guard = guard.wrapping_add(1);
            if guard > 3_000_000_000 {
                break;
            }
        }
    }
    crate::security::boot_aggregate::before_init();
    // The features this kernel is built with, as one digest a boot log can be
    // held to (tools/nonos_own_image/started.py).
    crate::sys::serial::println(features_line().as_bytes());
    boot_log::ok("UKERNEL", "Creating init");
    let init_pid = match create_process("init", ProcessState::Running, Priority::High) {
        Ok(pid) => pid,
        Err(e) => {
            boot_log::error("Failed to create init process");
            crate::boot::stop("Init process creation failed", e)
        }
    };
    crate::sys::bench::mark(b"init_process_created");
    if let Err(_) = create_address_space(init_pid) {
        boot_log::error("Failed to create init address space");
        crate::boot::stop("Init address space creation failed", "")
    }
    let Ok(init_stack) = crate::kernel_core::process_spawn::allocate_kernel_stack(init_pid) else {
        boot_log::error("Failed to allocate init kernel stack");
        crate::boot::stop("Init kernel stack allocation failed", "")
    };
    CURRENT_PID.store(init_pid, Ordering::SeqCst);
    // Started by hand, not by a switch, so its CPU time and the CPU it is on
    // are recorded here.
    crate::process::accounting::cpu_hand_to(init_pid);
    crate::process::scheduler::selection::adopt_current(init_pid);
    boot_log::ok("UKERNEL", "Entering userspace");
    crate::sys::bench::mark(b"init_enter_userspace");
    // Init runs on the stack it was given, not on the own stack of the boot CPU,
    // which a CPU parks on once a process it ran has exited (arch::park_stack).
    crate::arch::park_stack::run_on_task_stack(init_stack, enter_init)
}

extern "C" fn enter_init(_: *const ()) -> ! {
    crate::userspace::run_init()
}

/// `[IMAGE] features <count> sha256 <digest>`, from build_features_digest.rs.
const fn features_line() -> &'static str {
    concat!(
        "[IMAGE] features ",
        env!("NONOS_KERNEL_FEATURES_COUNT"),
        " sha256 ",
        env!("NONOS_KERNEL_FEATURES_DIGEST")
    )
}
