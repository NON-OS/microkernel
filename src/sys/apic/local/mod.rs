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

pub(super) mod constants;
mod eoi;
mod init;
mod oneshot;
mod program;
mod rebind;
pub(super) mod regs;
mod shape;
mod report;
mod snapshot;
mod state;
mod stop_timer;
mod timer;
mod x2apic;

pub use constants::{LAPIC_PHYS_BASE, TIMER_VECTOR};
pub use eoi::eoi;
pub use init::init_local_apic;
pub use oneshot::{arm_oneshot, setup_oneshot};
pub use program::{ack_error, init_ap_local_apic, lapic_phys_base};
pub use rebind::rebind_to_virt;
pub use report::report_local_timer;
pub use snapshot::{lapic_state, local_apic_id};
pub use state::LAPIC_INIT;
pub use stop_timer::stop_timer;
pub use timer::setup_timer;
