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

#[cfg(test)]
mod call_refusal_tests;
#[cfg(test)]
mod cap_check_tests;
#[cfg(test)]
mod cap_deny_line_tests;
#[cfg(test)]
mod cap_deny_repeat_tests;
#[cfg(test)]
mod cap_deny_tail_tests;
#[cfg(test)]
#[path = "../../../../../src/syscall/microkernel/capability/errno_of.rs"]
mod errno_of;
#[cfg(test)]
mod errno_of_tests;
#[allow(dead_code)]
#[path = "../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
#[cfg(test)]
mod exit_group_tests;
// The decision of MkJob, beside the errnos it reads as it is in the kernel; its
// tests and harnesses are in crate::job_control.
#[path = "../../../../../src/syscall/microkernel/job_decide.rs"]
pub mod job_decide;
#[cfg(test)]
mod no_bgrt_tests;
#[cfg(test)]
#[path = "../../../../../src/syscall/microkernel/acpi/owner_gate.rs"]
pub mod owner_gate;
#[cfg(test)]
mod owner_gate_names_tests;
#[cfg(test)]
mod owner_gate_tests;
#[cfg(test)]
mod refusal_words_tests;
#[path = "../../../../../src/syscall/microkernel/retired.rs"]
pub mod retired;
#[cfg(test)]
mod retired_tests;

pub mod caps_of;
pub mod enqueued_at;
pub mod reply_dest;
pub mod wait;
