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

//! The machine's tick count and the work paced by it.
//!
//! Every CPU takes the timer interrupt, each from a timer of its own, but
//! the tick count is the machine's clock: counted on all of them it ran as
//! many times fast as there were CPUs online. So only the boot CPU calls
//! these. The rest of the tick handler is per CPU: its time slice, its
//! sleepers sweep and its preemption.

use super::hooks;
use super::state;

/*
 * The load average's weights are worked for a five-second sample
 * (`process/scheduler/loadavg/math.rs`); the preemption timer runs at 100 Hz.
 */
const LOAD_SAMPLE_TICKS: u64 = 500;
/// A second of ticks, at 100 Hz.
#[cfg(feature = "nonos-dev-attest")]
const STUCK_LOOK_TICKS: u64 = 100;

/// Count one tick of the machine's clock.
pub(crate) fn advance() {
    state::increment_ticks();
    if option_env!("NONOS_FBCONSOLE").is_some() {
        super::heartbeat::on_tick(state::get_ticks());
    }
}

/// The work that runs every so many ticks of the machine's clock.
pub(crate) fn paced_work() {
    if state::get_ticks() % 10 == 0 {
        crate::arch::acpi_power_button_tick(state::get_ticks());
    }

    // A program that stopped reading its messages, once a second, in a
    // development kernel alone (process/stuck).
    #[cfg(feature = "nonos-dev-attest")]
    if state::get_ticks() % STUCK_LOOK_TICKS == 0 {
        crate::process::stuck::look();
    }

    if state::get_ticks() % LOAD_SAMPLE_TICKS == 0 {
        crate::process::scheduler::loadavg::update_load_averages();
    }

    #[cfg(all(target_arch = "x86_64", feature = "nonos-arch-iommu"))]
    crate::arch::x86_64::iommu::unit::fault::poll_faults(state::get_ticks());

    hooks::invoke_hook();
}
