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

//! The boot DMA pass (boot::handoff::types::dma_pass) run on this machine,
//! after the loader's record was accepted and before any remapping unit is
//! touched. `hw.rs` is the hardware the pass reads and writes, the two pure
//! rules it leans on are `stolen_rule.rs` and `memory_rule.rs`, and
//! `kept.rs` holds what it decided for the bring-up that follows.

use crate::boot::handoff::types::dma_pass::MAX_RMRRS;
use crate::boot::handoff::types::dma_plan::same_device;
use crate::boot::handoff::types::memory;

mod hw;
pub mod hw_rule;
pub mod kept;
pub mod memory_rule;
mod pass;
pub mod stolen_rule;
pub mod stop_rule;
mod walk;

pub use pass::run_boot_pass;
