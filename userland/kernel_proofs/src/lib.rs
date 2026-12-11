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

//! Host-runnable proofs for kernel isolation and authorization, run on the
//! the source of kernel pulled in by `#[path]`; test groups in proofs_*.rs.

extern crate alloc;

pub mod arch;
pub mod arm_guest_regs;
#[cfg(test)]
mod audit_percpu;
#[cfg(test)]
mod clock_page_map;
#[cfg(test)]
mod crypto_reply_tests;
#[cfg(test)]
mod reply_drain_tests;
#[cfg(test)]
mod entry_state_tests;
#[cfg(test)]
mod fresh_leaf_tests;
#[cfg(test)]
mod group_end_tests;
#[cfg(test)]
mod irq_bind_order_tests;
#[cfg(test)]
mod mapping_records_tests;
#[cfg(test)]
mod mmio_va;
#[cfg(test)]
mod proof_ring;
#[cfg(test)]
mod id_cert_entries;
#[cfg(test)]
mod attest_pace;
#[cfg(test)]
mod attest_whole;
#[cfg(test)]
mod rtc_time;
#[cfg(test)]
mod switch_refs_tests;
#[cfg(test)]
mod tpm_seal_finish_pin;
#[cfg(test)]
mod wx_install_pins;
#[cfg(test)]
mod live_boot_tests;
#[cfg(test)]
mod caps_lock_order_tests;
#[cfg(test)]
mod held_lock_order_tests;
pub mod bus;
#[cfg(test)]
pub mod libc_ipc_slice;
pub mod send_consent;
pub mod capabilities;
#[cfg(any(test, feature = "fuzz"))]
pub mod crypto;
pub mod device_windows;
#[cfg(test)]
pub mod dmar_scope;
pub mod driver_end;
/// The driver-grant surface (A10): the cap of each call, hold and grant.
pub mod driver_grants;
pub mod elf;
pub mod fb_frame;
pub mod fs;
#[cfg(test)]
pub mod hardware;
// Copies of admitted programs, found by the measurement of the gate.
pub mod admitted_copies;
#[cfg(test)]
pub mod idt_vectors;
// Capsule against capsule over the surface rules: a standing regression.
#[cfg(test)]
pub mod block_lend;
pub mod direct_pick;
pub mod import_read;
pub mod iommu_command;
#[cfg(test)]
mod isolation;
#[cfg(kani)]
mod kani_proofs;
// The decision of MkJob, as the kernel makes it (docs/kernel/job-control-stop.md).
#[cfg(any(test, kani))]
mod job_control;
/// The card of a lab build: who reaches it, which function its driver claims.
#[cfg(any(test, kani))]
pub mod lab_cards;
pub mod memory;
/// What the flags argument of MkMmap may carry.
pub mod mmap_flags;
pub mod pci_quirk_bits;
#[cfg(test)]
pub mod process;
/// The test groups, named at the root with what they share (proofs.rs).
#[cfg(test)]
mod proofs;
pub mod security;
/// Which registered services take Network to reach.
#[path = "../../../src/services/registry/policy.rs"]
pub mod service_policy;
pub mod services;
/// What init reads setup to have asked for.
pub mod setup_outcome;
/// How far one program may go starting others.
pub mod spawn_bounds;
/// Where the stdout of a spawned child goes.
pub mod stdio_route;
pub mod store_copy_span;
pub mod store_errno;
/// The rename rule of the file service.
pub mod vfs_rename;
#[cfg(test)]
pub use proofs::*;
#[cfg(test)]
mod dead_parser_tests;
mod mmap_masked;
#[cfg(test)]
mod registry_support;
pub mod spec;
pub mod sys;
pub mod syscall;
pub mod time;
pub mod usercopy;
pub mod workbench_rule;
#[cfg(test)]
mod iommu_docs_tests;
