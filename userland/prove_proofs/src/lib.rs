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

//! Host proofs for nonos.prove: its pure half, the files that ship, fed what
//! the kernel and the registrar would hand it. The records come from the
//! kernel's own encoders over trees built the enroll tool's way, the registry
//! from `Registry` itself, so a layout one side writes and the other does not
//! read fails here rather than on the machine.

extern crate alloc;

/// libc's readers of the kernel's records, at the path the half imports.
pub mod abi;
/// The capsule's pure half, each file mounted where its imports expect.
pub mod assemble;
/// The headless job's answers, state and exit rule, the files that ship.
pub mod job;
/// The headless job's argv parse, the file that ships.
#[path = "../../capsule_prove/src/job/bound.rs"]
pub mod job_bound;
/// The headless job's failure status from a kernel return, the file that ships.
#[path = "../../capsule_prove/src/job/receipt_entry.rs"]
pub mod job_receipt_entry;
#[path = "../../capsule_prove/src/job/receipt_slot.rs"]
pub mod job_receipt_slot;
#[path = "../../capsule_prove/src/job/receipt_step.rs"]
pub mod job_receipt_step;
/* The Terminal's side of the same frames, held to the prover's bytes. */
/// The memory floor of the window and its words, the file that ships.
#[path = "../../capsule_prove/src/app/floor.rs"]
pub mod floor;
#[path = "../../capsule_prove/src/job/status.rs"]
pub mod job_status;
/// The kernel's `MkBootSlots` slot and record encoders, unchanged.
pub mod kernel_slots;
/// The market half of capsule_prove, the files that ship.
pub mod market;
#[path = "../../capsule_terminal/src/term/terminal/agentproof/receipt_frame.rs"]
pub mod terminal_receipt_frame;

#[cfg(test)]
mod fixture;
/// libc's heap span, over a simulated \`MkMmap\`.
#[cfg(test)]
mod heap;
/// The kernel's \`MkMmap\` and \`MkMunmap\`, simulated, where libc's span
/// imports them.
#[cfg(test)]
mod mem;
#[cfg(test)]
mod tests;
