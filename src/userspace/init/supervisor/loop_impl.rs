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

//! Init's residual loop after every capsule has been spawned. Walks
//! the lifecycle registry once per second; any capsule that exited is
//! observed `Dead` on its next IPC. The kernel does not actively
//! probe capsules: liveness arrives through the existing process
//! state machine.

use crate::process::core::Priority;

const TICK_INTERVAL_MS: u64 = 1000;

pub(crate) fn init_loop() -> ! {
    let mut last_tick = 0u64;
    #[cfg(feature = "microkernel-setup-wizard")]
    let mut desktop_started = false;
    let mut boosted = false;
    loop {
        let now = crate::time::timestamp_millis();
        if now >= last_tick + TICK_INTERVAL_MS {
            crate::services::lifecycle::tick();
            super::watch::tick(now);
            super::super::spawn_plan::spawn_late();
            crate::hardware::boot_census::tick(crate::sys::clock::since_boot_ms());
            #[cfg(feature = "nonos-matrix-usb-probe")]
            crate::hardware::block_device::probe::tick(crate::sys::clock::since_boot_ms());
            last_tick = now;
        }
        #[cfg(feature = "microkernel-setup-wizard")]
        if !desktop_started {
            desktop_started = super::after_setup::poll();
        }
        // Init runs at Priority::Low so an idle system spends its cycles on the
        // apps, but the window-instance drain below (and the focus-frame
        // delivery inside it) must not be starved: a busy-yielding app with a
        // network fetch in flight would otherwise keep a low-priority init off
        // the single CPU, so a dock click never opened its second window. Raise
        // to Normal while there is queued window work and drop back to Low when
        // idle, so the drain runs promptly without making an idle init costly.
        let want = crate::process::core::ending::unscanned()
            || crate::userspace::init::instance_spawns_pending()
            || crate::userspace::init::installs_pending()
            || crate::userspace::init::prove_job_pending();
        if want != boosted {
            super::park::set_init_priority(if want { Priority::Normal } else { Priority::Low });
            boosted = want;
        }
        // Perform any window-instance spawns the shell requested. Running
        // them here, in init's context, keeps the heavy spawn out of the
        // calling capsule's syscall, which is what stopped the caller from
        // resuming (it faulted on its own code under the wrong page tables).
        crate::userspace::init::service_instance_spawns();
        crate::arch::acpi_from_init();
        crate::userspace::init::service_installs();
        crate::userspace::init::service_prove_job();
        #[cfg(all(feature = "nonos-capsule-driver-apple-hid", target_arch = "aarch64"))]
        crate::arch::apple_hid_from_init();
        // A flag raised init behind `boosted`; the next idle pass lowers it.
        if crate::process::exit::end_flagged() {
            boosted = true;
        }
        super::park::park();
    }
}
