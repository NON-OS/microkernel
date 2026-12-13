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

//! The start rule as the kernel asks it (start_rule.rs): about one pid, read
//! from the process table, with one `[CAP-DENY] start` line for a refusal.
//! A subject with no pid, or with no live record, reads as rooted: the
//! answer may only ever be the stricter one.

use super::start_rule::{admits, Deny, Form};

/// Ask the start rule whether `pid` may make a start of `form`, before any
/// hold or copy save the second ask of capsule_load/parent.rs; EPERM if not.
pub fn check(form: Form, pid: Option<u32>) -> Result<(), Deny> {
    let rooted = pid.map_or(true, crate::process::rooted);
    admits(form, rooted).inspect_err(|_| {
        let pid = pid.unwrap_or(0);
        let line = alloc::format!("[CAP-DENY] start: pid={pid} form={}", form.name());
        crate::sys::serial::println(line.as_bytes());
    })
}
