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
#[path = "dev_root_code_tests.rs"]
#[cfg(test)]
mod dev_root_code_tests;
/// How large each artifact of a capsule load or spawn may be (NKA-2026-051).
#[path = "artifact_bounds/mod.rs"]
pub mod artifact_bounds;
/// The demand-fault budget, one per thread group (NKA-2026-052).
#[path = "demand_book/mod.rs"]
pub mod demand_book;
/// Which process owns which address space, read without the paging lock.
#[path = "asid_directory/mod.rs"]
pub mod asid_directory;
/// MkForeignWait returns once a message comes to its caller's own inbox.
#[path = "foreign_wake/mod.rs"]
pub mod foreign_wake;
/// A Linux guest's lazily granted spans (process/foreign/lazy).
#[path = "foreign_lazy/mod.rs"]
pub mod foreign_lazy;
/// Small blocks kept by size in front of the kernel heap's hole lists.
#[path = "heap_bins/mod.rs"]
pub mod heap_bins;
/// MkLocalSign and MkLocalVerify hash an image a bounded chunk at a time.
#[path = "image_digest/mod.rs"]
pub mod image_digest;
/// A Linux app's kept home and installs, read only by ForeignExec.
#[path = "kept_name/mod.rs"]
pub mod kept_name;
/// The person's files' objects, reached by number only, and no MkData name.
#[path = "user_obj/mod.rs"]
pub mod user_obj;
/// The kernel's console lines kept for `log`, never on a hardened image.
#[path = "log_tail/mod.rs"]
pub mod log_tail;
/// A family's syscall set, said for the project's measuring on a debug build.
#[path = "measure_line/mod.rs"]
pub mod measure_line;
/// A guest's peer calls hold its own lock, not one over every guest.
#[path = "peer_stripe/mod.rs"]
pub mod peer_stripe;
/// A Linux guest named on a release console only as "foreign".
#[path = "serial_who/mod.rs"]
pub mod serial_who;
/// The run a SERVES capsule launched ends with that capsule's process.
#[path = "served_run/mod.rs"]
pub mod served_run;
/// The paging manager's lock, handed over in the order it was asked for.
#[path = "ticket_lock/mod.rs"]
pub mod ticket_lock;

/// The nsh/1 host's gate: the server profile alone, and the split.
#[path = "nsh_gate/mod.rs"]
pub mod nsh_gate;

/// Each `formal/` invariant held to the Rust it abstracts.
#[cfg(test)]
#[path = "formal_model/mod.rs"]
pub(crate) mod formal_model;

/// A dying process releases its reply name only while it owns it (H-19).
#[path = "reply_owner/mod.rs"]
pub mod reply_owner;
