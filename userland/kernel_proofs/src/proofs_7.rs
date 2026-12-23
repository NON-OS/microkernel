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

//! Host proofs, group 7 of 9: test modules mounted by path
//! from proofs.rs, each at its own file.

/// L55: init waits for the ACPI capsule's first publish pass, bounded.
#[path = "acpi_first_pass_wait/mod.rs"]
pub mod acpi_first_pass_wait;
#[path = "acs_groups/mod.rs"]
pub mod acs_groups;
/// The boot aggregate runs before init and its table is staged and checked.
#[path = "boot_aggregate_wiring/mod.rs"]
mod boot_aggregate_wiring;
#[path = "boot_bus_master/mod.rs"]
pub mod boot_bus_master;
#[path = "boot_framebuffer/mod.rs"]
pub mod boot_framebuffer;
/// The bring-up trace: each device by its last event, and nothing when off.
#[path = "bringup_trace/mod.rs"]
pub mod bringup_trace;
/// An empty image read from the store is refused by its own name (B-02).
#[path = "built_gate/mod.rs"]
mod built_gate;
#[path = "claim_holders/mod.rs"]
pub mod claim_holders;
#[path = "claim_holds/mod.rs"]
pub mod claim_holds;
#[path = "claim_restore/mod.rs"]
pub mod claim_restore;
#[path = "claim_scanout/mod.rs"]
pub mod claim_scanout;
#[path = "claim_stage/mod.rs"]
pub mod claim_stage;
#[path = "claim_wipe/mod.rs"]
pub mod claim_wipe;
#[path = "confine_map_fail/mod.rs"]
pub mod confine_map_fail;
#[path = "console_gate/mod.rs"]
pub mod console_gate;
/// The boot DMA pass as the kernel runs it on x86_64.
#[path = "dma_boot/mod.rs"]
pub mod dma_boot;
#[path = "dma_direction/mod.rs"]
pub mod dma_direction;
/// The DMA hand-off record and the rule the kernel checks it by.
#[path = "dma_handoff/mod.rs"]
pub mod dma_handoff;
/// What the loader checked of the kernel, from its verdict to every reader.
#[path = "handoff_proof/mod.rs"]
pub mod handoff_proof;
/// why there is no boot framebuffer, loader to kernel to userland.
#[path = "handoff_refusal/mod.rs"]
pub mod handoff_refusal;
/// A VMware backdoor call is answered for the vmmouse capsule alone.
#[path = "hv_backdoor_rule/mod.rs"]
pub mod hv_backdoor_rule;
#[path = "input_authority_tests.rs"]
mod input_authority_tests;
#[path = "iommu_own_id/mod.rs"]
pub mod iommu_own_id;
#[path = "iommu_release/mod.rs"]
pub mod iommu_release;
/// A direct reply carries the token of the call it answers.
#[path = "ipc_reply_token/mod.rs"]
pub mod ipc_reply_token;
#[path = "irq_bind_rollback_tests.rs"]
mod irq_bind_rollback_tests;
/// Every linker symbol the kernel declares is one its image defines.
#[path = "link_symbols/mod.rs"]
pub mod link_symbols;
/// The kernel log's serial echo: its budget and the images it is on.
#[path = "log_budget/mod.rs"]
mod log_budget;
/// The kernel logger is started once per boot, after the heap.
#[path = "log_init/mod.rs"]
mod log_init;
/// An MMIO region is mapped whole or not at all.
#[path = "mmio_map_all/mod.rs"]
pub mod mmio_map_all;
/// A process's output and its requests are read from inboxes apart.
#[path = "own_inboxes/mod.rs"]
pub mod own_inboxes;
/// Each CPU has a just-restored flag of its own.
#[path = "restored_slot_tests.rs"]
mod restored_slot_tests;
/// The rollback record, version 2, and the rule the kernel reads it by.
#[path = "rollback_record/mod.rs"]
pub mod rollback_record;
/// Init's driver stages come up in the order their declared needs give.
#[path = "spawn_order/mod.rs"]
pub mod spawn_order;
