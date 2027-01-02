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

//! Symmetric multiprocessing: CPU descriptors and state, boot and AP
//! bring-up, IPIs and NMIs, per-CPU data, topology, ticket locks, spin
//! watching and shootdown serving.

extern crate alloc;

#[cfg(target_arch = "x86_64")]
mod ap;
#[cfg(target_arch = "aarch64")]
#[path = "ap/aarch64.rs"]
mod ap;
pub mod boot_budget;
pub mod boot_claim;
mod boot_park;
mod boot_race;
mod constants;
mod cpu;
mod cpu_descriptor;
mod cpu_id;
mod cpu_stage;
mod cpu_stage_text;
mod cpu_stats;
mod cpu_unregistered;
mod init;
mod ipi_handler;
mod long_wait;
mod long_wait_kernel;
mod panic_ipi;
mod preempt;
mod register_secondary;
mod responsive;
mod responsive_lock;
mod serve;
mod sole_cpu;
mod spin_holder_cpu;
mod spin_holders;
mod spin_report;
mod spin_verdict;
mod spin_wait;
mod spin_watch;
mod state;
mod stop_phase;
mod stop_state;
mod ticket;
mod ticket_guard;
mod types;

pub mod nmi;
pub mod percpu;
pub mod topology;
#[cfg(target_arch = "x86_64")]
pub mod trampoline;

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub use ap::*;
pub use constants::*;
pub use cpu::*;
pub use cpu_id::{cpu_id, current_cpu_id};
pub use cpu_stage::*;
pub use cpu_stats::*;
pub use init::*;
pub use ipi_handler::*;
pub use long_wait_kernel::LongWait;
pub use panic_ipi::{others_halted, send_panic_ipi};
pub use preempt::*;
pub use register_secondary::{register_secondary, retire_secondary};
pub use responsive::lock_responsive;
pub use responsive_lock::Responsive;
pub use serve::{in_serve_units, serve_shootdowns, SERVE_UNIT};
pub use sole_cpu::sole_cpu_apic_id;
pub(crate) use state::{cpu_count, cpu_is_online, cpu_is_starting, cpu_never_answers, cpus_online};
pub(crate) use stop_state::{
    free_after_stop, last_cpu, lock_to_stop, missed_locks, read_to_stop, stop_begins, stop_begun,
    stop_done,
};
pub use ticket::{TicketGuard, TicketMutex};
pub use types::*;
