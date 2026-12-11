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

//! Guests the caller supervises: the calls of the Linux personality.

use crate::syscall::abi::tag4;

/// A process with no capabilities, supervised by the caller, for code never verified.
pub const SYS_FOREIGN_SPAWN: u64 = tag4(b"MFSP");
/// Give such a process an entry point and make it runnable.
pub const SYS_FOREIGN_START: u64 = tag4(b"MFST");
/// Wait for a guest of the caller to make a refused syscall; take its registers.
pub const SYS_FOREIGN_WAIT: u64 = tag4(b"MFWT");
/// Answer one parked guest with the value its `rax` receives.
pub const SYS_FOREIGN_REPLY: u64 = tag4(b"MFRP");
/// Copy a parked guest registers out, in `struct sigcontext` order.
pub const SYS_FOREIGN_CONTEXT: u64 = tag4(b"MFCX");
/// Answer a parked guest with a context: a signal handler, or its return.
pub const SYS_FOREIGN_SIGNAL: u64 = tag4(b"MFSG");
/// Stop a guest thread that is running its own code at its next timer tick,
/// and hand it over parked, so a signal can be delivered to it.
pub const SYS_FOREIGN_INTERRUPT: u64 = tag4(b"MFIN");
/// Set the thread handler of the process, mark one of its threads for it, or
/// return from it (adr/0002-thread-redirect.md).
pub const SYS_THREAD_REDIRECT: u64 = tag4(b"MTRD");
/// Back a span of the address space of a guest with fresh frames.
pub const SYS_PEER_MAP: u64 = tag4(b"MPMP");
/// Copy bytes between the caller and a guest it supervises.
pub const SYS_PEER_COPY: u64 = tag4(b"MPCP");
/// Set the protection of pages a guest already has.
pub const SYS_PEER_PROTECT: u64 = tag4(b"MPPT");
/// Read rows of the bytes of a guest at a stride in one call, the bytes between
/// them untouched.
pub const SYS_PEER_READ_ROWS: u64 = tag4(b"MPRR");
/// Pin a guest pixels as a surface read in place, shared read-only.
pub const SYS_PEER_PIN: u64 = tag4(b"MPPN");
/// Give up a surface a pin made.
pub const SYS_PEER_UNPIN: u64 = tag4(b"MPUP");
/// A thread inside a guest, sharing its address space.
pub const SYS_FOREIGN_THREAD: u64 = tag4(b"MFTH");
/// The thread pointer a guest thread wakes with.
pub const SYS_PEER_TLS: u64 = tag4(b"MPTL");
/// A second process holding the register state of a guest.
pub const SYS_FOREIGN_FORK: u64 = tag4(b"MFFK");
/// Take pages back from a guest, which exec needs.
pub const SYS_PEER_UNMAP: u64 = tag4(b"MPUN");
/// Replace the program a parked guest is running.
pub const SYS_FOREIGN_EXEC: u64 = tag4(b"MFEX");
/// Retired (retired.rs): EINVAL to every caller.
pub const SYS_LINUX_RUN_NET: u64 = tag4(b"MLRN");
/// The guest family of a Linux personality, as the anonymity fronts ask of it.
pub const SYS_FAMILY_FACT: u64 = tag4(b"MFAF");
/// The Linux run role serves the one listener of its guest to one capsule.
pub const SYS_SERVE_ONE: u64 = tag4(b"MSRV");
