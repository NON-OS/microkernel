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

//! The release rule on the kernel's answer, apart from the call, so the
//! host proofs run it: a credential goes only to a process the kernel
//! names a workbench for (id not 0) whose workbench holds the grant. Any
//! error from the call (EPERM, EINVAL for a host the kernel will not read)
//! is a refusal.

pub fn allowed(answer: Result<(u64, bool), i64>) -> bool {
    matches!(answer, Ok((id, true)) if id != 0)
}
