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

//! The boot DMA pass as the kernel runs it on x86_64: the stolen memory and
//! memory map rules and the record kept for bring-up (arch/x86_64/dma_pass),
//! mounted from the kernel, and the hardware side read as text.

pub use super::dma_handoff::dma_pass::MAX_RMRRS;
pub use super::dma_handoff::dma_plan::same_device;

/// The memory types of the hand-off map, numbered as UEFI numbers them.
pub mod memory {
    pub mod memory_type {
        pub const RESERVED: u32 = 0;
        pub const ACPI_NVS: u32 = 10;
    }
}

#[path = "../../../../src/hardware/broker/claim/boot_blocked_rule.rs"]
pub mod boot_blocked_rule;
#[path = "../../../../src/arch/x86_64/dma_pass/hw_rule.rs"]
pub mod hw_rule;
#[path = "../../../../src/arch/x86_64/dma_pass/kept.rs"]
pub mod kept;
#[path = "../../../../src/arch/x86_64/dma_pass/memory_rule.rs"]
pub mod memory_rule;
#[path = "../../../../src/arch/x86_64/dma_pass/stolen_rule.rs"]
pub mod stolen_rule;
#[path = "../../../../src/arch/x86_64/dma_pass/stop_rule.rs"]
pub mod stop_rule;

#[cfg(test)]
mod bringup_glue_tests;
#[cfg(test)]
mod claim_glue_tests;
#[cfg(test)]
mod claim_rule_tests;
#[cfg(test)]
mod extended_state_order_tests;
#[cfg(test)]
mod glue_tests;
#[cfg(test)]
mod hw_rule_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod memory_tests;
#[cfg(test)]
mod stolen_tests;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
mod whole_machine_tests;
#[cfg(test)]
mod whole_machines;
