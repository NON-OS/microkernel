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

//! `for_pid` names the reply inbox of a process: the one its PCB records, else the
//! default `proc.<pid>`.

extern crate alloc;

use alloc::string::String;

pub(super) fn for_pid(pid: u32) -> String {
    crate::process::get_process(pid)
        .and_then(|pcb| pcb.reply_inbox())
        .map(|n| String::from(n.as_str()))
        .unwrap_or_else(|| alloc::format!("proc.{}", pid))
}
