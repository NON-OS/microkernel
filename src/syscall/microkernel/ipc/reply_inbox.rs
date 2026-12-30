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

//! `for_pid` names the inbox the calls of a process are answered in:
//! `answers.<pid>` for a capsule spawned with a reply inbox, which stays the
//! round trips' of the kernel alone (answers_name.rs), else `proc.<pid>`, as
//! for a thread, which serves nothing.

extern crate alloc;

use alloc::string::String;

pub(super) fn for_pid(pid: u32) -> String {
    crate::process::get_process(pid)
        .and_then(|pcb| pcb.reply_inbox())
        .map(|_| crate::ipc::nonos_inbox::answers_name::answers(pid))
        .unwrap_or_else(|| alloc::format!("proc.{}", pid))
}
