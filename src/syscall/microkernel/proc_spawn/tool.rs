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

//! The start rule of the tool form (ADR 0006, the routes page) admits a
//! caller that carries the tool mark, is rooted, holds ProcessSpawn and
//! LocalSign, and was started through `MkToolRun` by a person. No process
//! carries the tool mark: `MkToolRun` writes none yet. So the rule admits
//! no caller, and every well-formed tool form is refused here, EPERM, with
//! one `[CAP-DENY]` line, before the request reserves or copies anything.

use super::super::errnos::ERRNO_PERM;

/// Refuse a well-formed tool form: EPERM, with the line naming the caller.
pub(super) fn refused() -> i64 {
    let caller = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} tool form, no tool mark");
    crate::sys::serial::println(line.as_bytes());
    ERRNO_PERM
}
