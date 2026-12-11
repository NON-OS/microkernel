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

//! `emit`: writes the `[SPAWN]` line with name, pid, caps and entry in one
//! serial write so boot checks can parse it.

pub(super) fn emit(name: &str, pid: u32, caps: u64, entry: u64) {
    // One write: boot judges parse this line, so no other CPU lands inside.
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[SPAWN] name=").str(name.as_bytes()).str(b" pid=").hex(pid as u64);
    l.str(b" caps=").hex(caps).str(b" entry=").hex(entry).end();
}
