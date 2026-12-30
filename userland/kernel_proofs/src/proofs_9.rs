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

//! Host proofs, group 9 of 9: test modules mounted by path
//! from proofs.rs, each at its own file.

#[path = "argv_before_run_tests.rs"]
#[cfg(test)]
mod argv_before_run_tests;
/// How large each artifact of a capsule load or spawn may be (NKA-2026-051).
#[path = "artifact_bounds/mod.rs"]
pub mod artifact_bounds;
/// Which process owns which address space, read without the paging lock.
#[path = "asid_directory/mod.rs"]
pub mod asid_directory;
#[path = "capsule_verify_same_tests.rs"]
#[cfg(test)]
mod capsule_verify_same_tests;
/// The demand-fault budget, one per thread group (NKA-2026-052).
#[path = "demand_book/mod.rs"]
pub mod demand_book;
/// Enrolment closes after a few wrong codes (NKA-2026-073).
/// An enrolment is answered by its 32-bit code alone.
#[path = "dev_root_answer/mod.rs"]
pub mod dev_root_answer;
#[path = "dev_root_code_tests.rs"]
#[cfg(test)]
mod dev_root_code_tests;
#[path = "dev_root_misses/mod.rs"]
pub mod dev_root_misses;
/// The lazily granted spans of a Linux guest (process/foreign/lazy).
#[path = "foreign_lazy/mod.rs"]
pub mod foreign_lazy;
/// MkForeignWait returns once a message comes to the inbox of its caller.
#[path = "foreign_wake/mod.rs"]
pub mod foreign_wake;
#[path = "frame_free_order_tests.rs"]
#[cfg(test)]
mod frame_free_order_tests;
/// Small blocks kept by size in front of the hole lists of the kernel heap.
#[path = "heap_bins/mod.rs"]
pub mod heap_bins;
/// MkLocalSign and MkLocalVerify hash an image a bounded chunk at a time.
#[path = "image_digest/mod.rs"]
pub mod image_digest;
/// A Linux app kept home and installs, read only by ForeignExec.
#[path = "kept_name/mod.rs"]
pub mod kept_name;
/// The console lines of the kernel kept for `log`, never on a hardened image.
#[path = "log_tail/mod.rs"]
pub mod log_tail;
#[path = "log_wipe_tests.rs"]
#[cfg(test)]
mod log_wipe_tests;
/// The syscall set of a family, said for the measuring of the project on a debug build.
#[path = "measure_line/mod.rs"]
pub mod measure_line;
/// The peer calls of a guest hold its own lock, not one over every guest.
#[path = "peer_stripe/mod.rs"]
pub mod peer_stripe;
/// Which kept exit status goes when the log is full (NKA-2026-047).
#[path = "reap_evict/mod.rs"]
pub mod reap_evict;
/// A Linux guest named on a release console only as "foreign".
#[path = "serial_who/mod.rs"]
pub mod serial_who;
/// The run a SERVES capsule launched ends with the process of that capsule.
#[path = "served_run/mod.rs"]
pub mod served_run;
/// One SMMU stream, one domain (NKA-2026-081).
#[path = "smmu_stream/mod.rs"]
pub mod smmu_stream;
/// The lock of the paging manager, handed over in the order it was asked for.
#[path = "ticket_lock/mod.rs"]
pub mod ticket_lock;
/// The person files' objects, reached by number only, and no MkData name.
#[path = "user_obj/mod.rs"]
pub mod user_obj;

/// The gate of the nsh/1 host: the server profile alone, and the split.
#[path = "nsh_gate/mod.rs"]
pub mod nsh_gate;

/// Each `formal/` invariant held to the Rust it abstracts.
#[cfg(test)]
#[path = "formal_model/mod.rs"]
pub(crate) mod formal_model;

/// A dying process releases its reply name only while it owns it (H-19).
#[path = "reply_owner/mod.rs"]
pub mod reply_owner;

/// A Command write leaves the latched error bits of Status as they are (NKA-2026-040).
#[path = "pci_half_write/mod.rs"]
pub mod pci_half_write;

/// Interrupt-context guards drop before a kill or a task switch (NKA-2026-152).
#[path = "irq_depth_glue/mod.rs"]
pub mod irq_depth_glue;

/// Every CPU carries CR4.MCE and CR4.DE alike (NKA-2026-153).
#[path = "cr4_baseline/mod.rs"]
pub mod cr4_baseline;

/// A trust-anchor key with valid_until_ms 0 does not expire (NKA-2026-158).
#[path = "ta_key_window/mod.rs"]
pub mod ta_key_window;

/// The namespace of the signing tool glob is the kernel (NKA-2026-160).
#[path = "glob_parity/mod.rs"]
pub mod glob_parity;

/// munmap books only the pages it unmapped (NKA-2026-163).
#[path = "munmap_books/mod.rs"]
pub mod munmap_books;

/// The panel is handed from the boot log to the desktop at its first frame.
#[cfg(test)]
#[path = "boot_log_owner/mod.rs"]
mod boot_log_owner;

/// The boot hold runs only with the log on screen (NKA-2026-164).
#[path = "boot_hold/mod.rs"]
pub mod boot_hold;

/// The signed IPC peer list of a capsule, at spawn and at every send (INT-2026-001).
#[path = "ipc_peer_list/mod.rs"]
pub mod ipc_peer_list;
#[path = "thought_grant/mod.rs"]
pub mod thought_grant;
#[path = "thought_kv/mod.rs"]
pub mod thought_kv;

/// Every boot stop at a notice names the power button.
#[cfg(test)]
#[path = "stop_notice_tests.rs"]
mod stop_notice_tests;
