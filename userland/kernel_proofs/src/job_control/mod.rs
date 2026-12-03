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
 * MkJob's decision, run as the kernel runs it: the file is included by path,
 * with the errno constants it reads beside it. The tests walk the refusal
 * table in docs/kernel/job-control-stop.md row by row and at its edges; the
 * Kani harnesses prove it never fails and that no pid outside the caller's
 * own children is told apart from another.
 */

#[path = "../../../../src/syscall/microkernel/errnos.rs"]
#[allow(dead_code)]
pub mod errnos;
#[path = "../../../../src/syscall/microkernel/job_decide.rs"]
pub mod job_decide;

#[cfg(kani)]
mod harness;
#[cfg(test)]
mod tests;
