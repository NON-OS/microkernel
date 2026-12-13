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

//! The arm of the tool form, kept for unit 8 of the ADR 0006 plan. Until
//! then `start_check::check` refuses the tool form to every caller first,
//! EPERM with one `[CAP-DENY] start` line, in `run` of mod.rs, so no
//! request reaches this arm and the line below is not printed. Unit 8
//! admits a tool form to a tool started by a person; the arm then answers
//! it, EPERM, before the request reserves or copies anything.

use super::super::errnos::ERRNO_PERM;

/// Refuse a well-formed tool form: EPERM, with the line naming the caller.
pub(super) fn refused() -> i64 {
    let caller = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} tool form, no tool mark");
    crate::sys::serial::println(line.as_bytes());
    ERRNO_PERM
}
