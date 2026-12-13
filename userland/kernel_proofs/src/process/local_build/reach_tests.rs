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

//! Inside the ceiling, the calls that would start a program or reach files
//! outside the file service refuse a local build before anything else.

use super::{at, body, LOCAL};

const TOOL_RUN: &str = include_str!("../../../../../src/syscall/microkernel/tool_run.rs");
const DATA_READ: &str = include_str!("../../../../../src/syscall/microkernel/data/read.rs");
const DATA_STAT: &str = include_str!("../../../../../src/syscall/microkernel/data/stat.rs");

#[test]
fn a_local_build_starts_no_tool_and_reads_no_data_volume() {
    for (name, src, head) in [
        ("MkToolRun", TOOL_RUN, "pub fn sys_tool_run("),
        ("MkDataRead", DATA_READ, "pub fn sys_data_read("),
        ("MkDataStat", DATA_STAT, "pub fn sys_data_stat("),
    ] {
        let f = body(src, head);
        let guard = at(f, "if crate::process::current_is_local_build()");
        let refusal = at(&f[guard..], " {\n        return ERRNO_PERM;");
        let cond = &f[guard..guard + refusal];
        assert!(
            cond == "if crate::process::current_is_local_build()"
                || cond == "if crate::process::current_is_local_build() || crate::process::current_is_rooted()",
            "{name}: the guard refuses"
        );
        assert!(guard < at(f, "\n    let "), "{name}: the guard comes first");
    }
    let api = body(LOCAL, "pub fn current_is_local_build(");
    assert!(api.contains("current_pid().map_or(true, is_local_build)"), "no pid reads as held");
}
