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

//! The boot layer: the loader handoff, firmware blobs, the x86_64
//! bring-up sequence, the panic path and `stop`, with the handoff queries
//! and interrupt helpers re-exported.

pub mod entry_marker;
pub mod firmware;
pub mod handoff;

#[cfg(target_arch = "x86_64")]
pub mod main;

pub(crate) mod panic;
mod stop;

pub use handoff::{get_handoff, is_initialized, total_memory};
pub use handoff::{BootHandoffV1, HandoffError, HANDOFF_MAGIC, HANDOFF_VERSION};
pub use panic::{
    disable_interrupts, enable_interrupts, halt, halt_loop, interrupts_enabled, without_interrupts,
};
pub use stop::{stop, stop_with};
