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

//! Host proofs, group 10: test modules mounted by path from proofs.rs,
//! each at its own file.

/// `nonos dev grant`: one capability at a time, never past the ceiling.
#[path = "dev_grant_tests.rs"]
mod dev_grant_tests;
/// Raw network access withheld at spawn outside a lab build.
#[path = "lab_net/mod.rs"]
pub mod lab_net;
/// A capsule can register the endpoint it serves (NKA-2026-142 follow-up).
#[path = "service_owner/mod.rs"]
pub mod service_owner;
/// The saved frame of the syscall entry, read from the assembly.
#[path = "syscall_frame_tests.rs"]
mod syscall_frame_tests;
/// The label of a thread: its text, and who may read it.
#[path = "thread_label_tests.rs"]
mod thread_label_tests;
/// The slot of a tool ends with the program that started it (NKA-2026-139).
#[path = "tool_slot/mod.rs"]
pub mod tool_slot;
/// The MMIO window of the TPM, kept from every driver.
#[path = "tpm_window_tests.rs"]
mod tpm_window_tests;

/// Each CPU timer fires for its tick and, between ticks, for a sleeper
/// deadline, so a timed wait ends at its own millisecond.
#[path = "wake_plan/mod.rs"]
pub mod wake_plan;

/// The time the host held each CPU, and the words a late timed wait is said in.
#[path = "steal_wait/mod.rs"]
pub mod steal_wait;

/// A mapping refused for want of memory names who holds the most.
#[path = "mem_short/mod.rs"]
pub mod mem_short;
/// The unmaps of a program the console says, and the count when it ends.
#[path = "munmap_said/mod.rs"]
pub mod munmap_said;

/// Install and remove stop at a block before reading its frame as a table.
#[path = "page_descend/mod.rs"]
pub mod page_descend;

/// TME is asked of the capability before any of its MSRs is read.
#[path = "tme_gate/mod.rs"]
pub mod tme_gate;

/// The hardening check reads only inside the kernel image read-only part.
#[path = "image_range/mod.rs"]
pub mod image_range;

/// An MMIO register access is placed against its region by its address.
#[path = "mmio_fit/mod.rs"]
pub mod mmio_fit;

/// A copy-on-write fault copies from the frame of the page.
#[path = "cow_copy_tests.rs"]
mod cow_copy_tests;

/// The mapper of the MMU refuses a large page before following it.
#[path = "mmu_block_tests.rs"]
mod mmu_block_tests;

/// The local APIC accessors take only register-shaped offsets.
#[path = "lapic_shape/mod.rs"]
pub mod lapic_shape;

/// The capability table follows the word of the process on every change.
#[path = "class_mask_follow_tests.rs"]
mod class_mask_follow_tests;

/// The frame allocator keeps its own frames and those of the image, and inits once.
#[path = "phys_own_frames_tests.rs"]
mod phys_own_frames_tests;

/// The CPU state is published once, read without unsafe.
#[path = "cpu_state_once_tests.rs"]
mod cpu_state_once_tests;

/// A second, read-only disk kept per role, never the NONOS disk.
#[path = "data_drive/mod.rs"]
pub mod data_drive;

/// A result a receive or wait could not write out is kept for the next call.
#[path = "undelivered/mod.rs"]
pub mod undelivered;

/// Freeing an address space is an unsafe fn; each caller says why it holds.
#[path = "cleanup_contract_tests.rs"]
mod cleanup_contract_tests;

/// The boot manages only what the map calls usable and keeps its live tables.
#[path = "boot_memory/mod.rs"]
pub mod boot_memory;

/// An MMIO access is made under the lock it was checked under.
#[path = "mmio_hold_tests.rs"]
mod mmio_hold_tests;

/// No PERM_COW mapping before a share count; an uncleared frame is not used as cleared.
#[path = "cow_refused_tests.rs"]
mod cow_refused_tests;

/// An MSI-X access checks its BAR still decodes where it was described.
#[path = "msix_bar_live/mod.rs"]
pub mod msix_bar_live;

/// The stage books of ADR 0004: bounds, accounts, entries, every release
/// and the reserve they keep.
#[path = "stage_books/mod.rs"]
pub mod stage_books;
