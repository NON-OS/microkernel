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

//! Core CPU support on aarch64: bring-up, barriers, feature and identity
//! registers, interrupt masking, wait and hwcap words.

mod barrier;
mod code_page;
mod code_sync;
mod control;
mod core_kind;
mod el0_access;
mod el0_sve;
pub mod features;
mod halt;
pub mod hwcap;
pub mod hwcap_read;
mod hwcap_rules;
mod icache;
pub mod id;
mod init;
mod irq;
pub mod percpu;
mod sctlr;
pub mod start_words;
mod wait;

pub use barrier::{data_sync_barrier, instruction_barrier, memory_barrier};
pub use code_page::sync_code;
pub(crate) use core_kind::own_core_kind;
pub use el0_access::{close_to_el0, has_pmu};
pub use features::{has_feature, CpuFeature};
pub use halt::halt;
pub use id::{cluster_id, core_id, cpu_affinity, cpu_id, mpidr_affinity, pack_affinity};
pub use init::init_cpu;
pub use irq::{disable_interrupts, enable_interrupts, interrupts_enabled};
pub use wait::{send_event, wait_for_event};
