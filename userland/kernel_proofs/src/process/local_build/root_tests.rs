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

//! Where a process is held in the store is read by the process itself and
//! the file service alone, and an ended process is never read as unrooted.

use super::{at, body, LOCAL, MARK};

const FILE_ROOT: &str = include_str!("../../../../../src/syscall/microkernel/process/file_root.rs");

#[test]
fn a_rooted_process_never_reads_as_the_whole_store() {
    let f = body(LOCAL, "pub fn file_root(");
    assert!(f.contains("let p = super::tool_mark::live(pid)?;"), "the root of a live record");
    let ended = "ProcessState::Zombie(_) | ProcessState::Terminated(_)";
    assert!(body(MARK, "pub(super) fn live(").contains(ended), "an ended pid has no root");
    let call = body(FILE_ROOT, "pub fn sys_file_root(");
    assert!(call.contains("let Some(root) = crate::process::file_root(pid) else"));
    assert!(call.contains("return ERRNO_SRCH;"));
    assert!(
        at(call, "may_read_root(caller, target, service)")
            < at(call, "crate::process::file_root(pid)"),
        "only the process or the file service learns a root"
    );
}
