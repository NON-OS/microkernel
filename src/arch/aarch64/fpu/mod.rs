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

//! FP, Advanced SIMD and SME state on aarch64: per-task save areas, lazy
//! enabling through CPACR_EL1 traps, and save and restore on a task switch.

mod context;
mod current;
mod enable;
pub mod guest;
pub mod held;
mod lazy;
mod pcb_slot;
mod restore;
mod save;
mod slot;
pub mod sme;
pub mod sme_layout;
pub mod sme_open;
#[cfg(feature = "nonos-proof-sme")]
pub mod sme_proof;
#[cfg(feature = "nonos-proof-sme")]
mod sme_redirect_proof;
#[cfg(feature = "nonos-proof-sme")]
mod sme_redirect_thread_proof;
mod sme_slot;
pub mod sme_switch;
#[cfg(feature = "nonos-proof-sme")]
mod sme_switch_proof;
pub(crate) mod sme_tpidr2;
mod switch;

pub use context::FpSimdContext;
pub(in crate::arch::aarch64) use enable::while_open;
pub use enable::{disable, enable};
pub use lazy::{try_enable_for_current_task, try_sme_for_current_task};
pub use pcb_slot::PcbArchFpu;
pub use restore::restore;
pub use save::save;
pub use slot::FpSimdSlot;
pub use switch::{prepare_incoming, save_outgoing};
