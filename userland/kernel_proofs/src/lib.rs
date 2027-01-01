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
mod attest_pace;
#[cfg(test)]
mod attest_whole;
pub mod bus;
pub mod capabilities;
#[cfg(test)]
mod caps_lock_order_tests;
#[cfg(test)]
mod clock_page_map;
#[cfg(any(test, feature = "fuzz"))]
pub mod crypto;
#[cfg(test)]
mod crypto_call_wipe_tests;
#[cfg(test)]
mod crypto_reply_tests;
pub mod device_windows;
#[cfg(test)]
pub mod dmar_scope;
pub mod driver_end;
/// The driver-grant surface (A10): the cap of each call, hold and grant.
pub mod driver_grants;
pub mod elf;
#[cfg(test)]
mod entry_state_tests;
pub mod fb_frame;
#[cfg(test)]
mod fresh_leaf_tests;
pub mod fs;
#[cfg(test)]
mod group_end_tests;
#[cfg(test)]
pub mod hardware;
#[cfg(test)]
mod held_lock_order_tests;
#[cfg(test)]
mod id_cert_entries;
#[cfg(test)]
mod ipc_payload_bounds_tests;
#[cfg(test)]
mod irq_bind_order_tests;
/// The kernel heap as it ships (src/memory/heap), its statistics and clock
/// stood in.
#[cfg(test)]
#[path = "../../../src/memory/heap"]
pub mod kernel_heap {
    pub mod constants;
    pub mod types;

    pub mod manager {
        pub static HEAP_STATS: super::types::HeapStatistics = super::types::HeapStatistics::new();

        pub fn get_timestamp() -> u64 {
            0
        }
    }
}
#[cfg(test)]
mod kernel_heap_wipe_tests;
#[cfg(test)]
pub mod libc_ipc_slice;
mod linux_box;
#[cfg(test)]
mod live_boot_tests;
#[cfg(test)]
mod mapping_records_tests;
#[cfg(test)]
mod mmio_lines_tests;
#[cfg(test)]
mod mmio_va;
#[cfg(test)]
mod private_write_wipe_tests;
#[cfg(test)]
mod proof_ring;
#[cfg(test)]
mod reply_drain_tests;
#[cfg(test)]
mod rng_seed_wipe_tests;
#[cfg(test)]
mod rtc_time;
pub mod send_consent;
#[cfg(test)]
mod stack_string_tests;
#[cfg(test)]
mod switch_refs_tests;
#[cfg(test)]
mod syscall_pointer_tests;
#[cfg(test)]
mod tpm_seal_finish_pin;
#[cfg(test)]
mod volume_key_wipe_tests;
#[cfg(test)]
mod wx_install_pins;
// Copies of admitted programs, found by the measurement of the gate.
pub mod admitted_copies;
#[cfg(test)]
pub mod idt_vectors;
// Capsule against capsule over the surface rules: a standing regression.
#[cfg(test)]
pub mod block_lend;
pub mod direct_pick;
pub mod gone_rule;
pub mod import_read;
pub mod iommu_command;
#[cfg(test)]
mod isolation;
#[cfg(kani)]
mod kani_proofs;
pub mod refusal_tally;
pub mod reply_spin;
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
pub mod store_order;
/// The rename rule of the file service.
pub mod vfs_rename;
#[cfg(test)]
pub use proofs::*;
#[cfg(test)]
mod dead_parser_tests;
#[cfg(test)]
mod inbox_split;
#[cfg(test)]
mod iommu_docs_tests;
mod iommu_release_time;
mod irq_held_off;
mod mmap_masked;
mod process_stuck;
#[cfg(test)]
mod procstat_redact_tests;
#[cfg(test)]
mod registry_support;
#[cfg(test)]
mod secret_wipe_paths_tests;
#[cfg(test)]
mod serial_share_tests;
pub mod spec;
#[cfg(test)]
mod stdin_nomem_tests;
#[cfg(test)]
#[path = "../../../src/syscall/microkernel/stdout_refused.rs"]
mod stdout_refused;
#[cfg(test)]
mod stdout_refused_tests;
pub mod sys;
pub mod syscall;
#[cfg(test)]
mod syscall_heap_bounds_tests;
#[cfg(test)]
mod syscall_reads_once_tests;
mod tick_stall;
pub mod time;
#[cfg(test)]
mod user_len_bound_tests;
pub mod usercopy;
pub mod userspace;
#[cfg(test)]
mod verify_target_tests;
pub mod workbench_rule;
/// Where on the kept disk a write may land.
#[cfg(any(test, kani))]
mod write_window;
