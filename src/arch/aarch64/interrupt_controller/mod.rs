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

//! aarch64 backend for `arch::interrupt_controller`, and the one place the
//! rest of the kernel takes, finishes and routes interrupts through. The GIC
//! stands behind it unless the device tree names an Apple AIC (`apple_aic`).

mod apple_aic;
pub mod bring_up;
pub mod entry;
mod gic_lines;
mod intid;
pub mod lines;
mod ops;

pub use intid::intid_of;
pub use ops::{broadcast_ipi, end_of_interrupt, local_id, send_ipi};

/// Say whether an IPI reaches every other core, on an Apple AIC. A reschedule
/// makes an idle core look at a run queue that holds nothing yet.
pub(crate) fn say_cores_reached() {
    if apple_aic::active() {
        apple_aic::say_reached(intid::SGI_RESCHEDULE);
    }
}

/// Whether an Apple AIC, not a GIC, stands behind this module.
pub(crate) fn is_apple() -> bool {
    apple_aic::active()
}
