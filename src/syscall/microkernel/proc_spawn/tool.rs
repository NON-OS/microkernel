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

//! The arms of the tool and the named forms, kept for unit 8 of ADR 0006.
//! `start_check::check`, in `run` of mod.rs, refuses the tool form first,
//! EPERM with one `[CAP-DENY] start` line, to every caller but a rooted
//! tool a caller started, holding LocalSign and ProcessSpawn; such a caller
//! reaches `refused`, EPERM too. The named form is EPERM at its routes
//! word, `named`. Both before the request reserves or copies anything.

use super::super::errnos::ERRNO_PERM;

/// Refuse a well-formed tool form: EPERM, with the line naming the caller.
pub(super) fn refused() -> i64 {
    let caller = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} tool form, not admitted yet");
    crate::sys::serial::println(line.as_bytes());
    ERRNO_PERM
}

/// Refuse the named start of a tool image (form.rs, `NamedForm`), on any
/// word: EPERM, with the line naming the caller, before its routes are read.
pub(super) fn named(_: super::form::NamedForm) -> i64 {
    let caller = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} named form, not admitted yet");
    crate::sys::serial::println(line.as_bytes());
    ERRNO_PERM
}
