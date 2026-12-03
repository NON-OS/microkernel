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

/*
 * MkJob's decision, run as the kernel runs it: job_decide.rs is included by
 * path in crate::syscall::microkernel, beside the errno constants it reads.
 * The tests walk the refusal table in docs/kernel/job-control-stop.md row by
 * row and at its edges; the Kani harnesses prove it never fails and that no
 * pid outside the caller's own children is told apart from another.
 */

pub use crate::syscall::microkernel::{errnos, job_decide};

#[cfg(kani)]
mod harness;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod order_tests;
