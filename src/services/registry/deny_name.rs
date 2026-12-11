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
//! The process a `[CAP-DENY]` line names beside its pid: its name as the
//! console shows names (sys/serial/who.rs, a Linux guest only "foreign"),
//! or "?" when it is gone or its name is held. A pid alone named no one in
//! a log that did not also keep the spawn lines.

use alloc::string::String;

/// Process `pid` name as a console shows it, never waiting on its lock.
pub(super) fn named(pid: u32) -> String {
    let name = crate::process::with_process(pid, |p| p.name.try_lock().map(|n| n.clone()));
    let name = name.flatten().unwrap_or_default();
    let shown = crate::sys::serial::shown_name(name.as_bytes());
    match core::str::from_utf8(shown) {
        Ok(s) if !s.is_empty() => String::from(s),
        _ => String::from("?"),
    }
}
