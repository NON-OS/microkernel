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

//! Process control block pieces that are pure enough to drive on the host.

// The selectors and register frames a thread crosses into user mode with.
#[cfg(test)]
#[path = "../../../../src/process/userspace"]
pub mod userspace {
    pub mod constants;
    pub mod frames;
    pub use constants::{USER_CS, USER_DS};
}

#[cfg(test)]
#[path = "../../../../src/process/signal/constants.rs"]
pub mod signal;

/// The end of the program that trapped, as the trap contract asks for it.
#[cfg(test)]
pub fn terminate_process_on_fault(signo: u8) -> ! {
    crate::arch::trap_tests::program_ends(signo)
}

#[path = "../../../../src/process/core/inbox_name.rs"]
pub mod inbox_name;
#[path = "../../../../src/process/core/inbox_name_str.rs"]
mod inbox_name_str;

// The per-process mmap VA allocator, and its guarded ranges.
#[allow(clippy::new_without_default)]
#[path = "../../../../src/process/mmap_va/mod.rs"]
pub mod mmap_va;

#[cfg(test)]
mod mmap_va_tests;
#[cfg(test)]
mod mmap_windows_tests;
// The rows one strided peer read moves, checked before any guest page.
#[path = "../../../../src/process/foreign/peer_rows_shape.rs"]
pub mod peer_rows_shape;
// The protection a supervisor may give the pages of its guest: never writable and
// executable at once, whatever the personality asked.
#[path = "../../../../src/process/foreign/peer_prot.rs"]
pub mod peer_prot;
#[cfg(test)]
mod peer_prot_tests;
// The Wayland bridge cut of a strided read into calls, held to the
// the limits of the kernel.
#[path = "../../../capsule_linux/src/linux/guest/mem_rows.rs"]
mod bridge_rows;
#[cfg(test)]
mod peer_rows_tests;

// A kill during a capsule spawn: the install is whole with respect to it.
// The context a supervisor hands back is one from_words took.
#[cfg(test)]
mod foreign_answer_tests;
#[cfg(test)]
mod spawn_kill_tests;
// The number a process is given is never one still held.
#[cfg(test)]
mod pid_alloc_tests;
// A spawn refused at any step: no half-made process is left.
#[cfg(test)]
mod spawn_refused_tests;

#[path = "../../../../src/process/core/cpu_time.rs"]
mod cpu_time;
#[cfg(test)]
mod cpu_time_call_tests;
#[path = "../../../../src/syscall/microkernel/time/cpu_time_rule.rs"]
mod cpu_time_rule;
#[cfg(test)]
mod cpu_time_sites_tests;
#[cfg(test)]
mod cpu_time_tests;

// A program this machine built: held to the file service on every thread and
// at every IPC entry point.
#[cfg(test)]
mod local_build;

// The start a tool makes: the root of its child, the two steps around the
// copies, the line, and where the kernel asks them.
#[cfg(test)]
mod tool_route;

// The children of a tool end with it, none given to pid 1.
#[cfg(test)]
mod tool_children;

// The authority cells, epoch, mint and reissue of `process::caps`: what a
// grant, revoke or thread join writes and what the syscall gate reads.
#[cfg(test)]
pub mod caps;

// The owners of the per-process counter slots: two live ids that share a
// slot are never charged, shown or cleared each other's counts.
#[path = "../../../../src/process/accounting/owner.rs"]
mod counter_owner;
#[cfg(test)]
mod counter_owner_tests;
#[cfg(test)]
mod counter_owner_wiring_tests;
