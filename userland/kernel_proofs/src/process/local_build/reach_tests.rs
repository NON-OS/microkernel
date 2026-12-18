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

const DEV_GRANT: &str = include_str!("../../../../../src/syscall/microkernel/dev_grant.rs");
const PROC_STAT: &str = include_str!("../../../../../src/syscall/microkernel/procstat.rs");

#[test]
fn a_local_build_neither_asks_nor_answers_a_console_grant() {
    let f = body(DEV_GRANT, "pub fn sys_dev_grant(");
    let guard = at(f, "if crate::process::current_is_local_build() {\n        return ERRNO_PERM;");
    assert!(guard < at(f, "match op {"), "the guard comes before every op");
}

#[test]
fn a_local_build_is_shown_its_own_group_alone() {
    let call = body(PROC_STAT, "pub fn sys_proc_stat(");
    let shown = at(call, "let pids = shown(caller, local);");
    assert!(at(call, "let caller = crate::process::current_pid().unwrap_or(0);") < shown);
    assert!(shown < at(call, "return pids.len() as i64;"), "the count probe counts what is shown");
    assert!(!call.contains("list_all_pids"), "every pid reaches the entries");
    let f = body(PROC_STAT, "fn shown(");
    let held = at(f, "if !local {\n        return pids;");
    let group = at(f, "let Some(group) = tgid(caller) else { return Vec::new() };");
    let kept = at(f, "pids.into_iter().filter(|pid| tgid(*pid) == Some(group)).collect()");
    assert!(held < group && group < kept);
    assert!(f.contains("p.tgid.load(Ordering::Relaxed)"), "the group, not the parent");
    let api = body(LOCAL, "pub fn is_local_build(");
    assert!(api.contains(".map_or(true, |p|"), "a pid with no record reads as held");
}

const HEADER: &str = include_str!("../../../../../src/syscall/microkernel/procstat_header.rs");
const FILL: &str = include_str!("../../../../../src/syscall/microkernel/procstat_header_fill.rs");
const ALIVE: &str = include_str!("../../../../../src/syscall/microkernel/process/alive.rs");

#[test]
fn a_local_build_reads_the_size_and_time_of_the_machine_and_no_counter() {
    let kept = ["total_ticks", "count", "version", "mem_total_kb", "uptime_ms", "cpus_online"];
    let blind = body(FILL, "pub(super) fn for_local_build(");
    let fields: Vec<&str> = body(HEADER, "pub struct ProcStatHeader {")
        .lines()
        .filter_map(|l| l.strip_prefix("        pub ")?.split(':').next())
        .collect();
    assert_eq!(fields.len(), 24, "every field of the header");
    for f in fields {
        let copied = format!("        {f}: h.{f},\n");
        let zeroed = [format!("        {f}: 0,\n"), format!("        {f}: [0; 3],\n")];
        let line = if kept.contains(&f) {
            copied
        } else {
            zeroed.into_iter().find(|z| blind.contains(z.as_str())).unwrap_or_default()
        };
        assert!(!line.is_empty() && blind.contains(&line), "{f}");
    }
    let call = body(PROC_STAT, "pub fn sys_proc_stat(");
    let local = at(call, "let local = crate::process::is_local_build(caller);");
    let swap = at(call, "let header = if local { for_local_build(&header) } else { header };");
    assert!(local < swap && swap < at(call, "write_user_value(buf_ptr, &header)"));
}

#[test]
fn a_local_build_learns_of_no_pid_outside_its_group() {
    let f = body(ALIVE, "pub fn sys_pid_alive(");
    let guard = at(
        f,
        "if crate::process::current_is_local_build() && !in_own_group(pid) {\n        return 0;",
    );
    assert!(guard < at(f, "find_by_pid(pid)"), "the guard comes before the table");
    let own = body(ALIVE, "fn in_own_group(");
    assert!(own.contains("r.tgid.load(Ordering::Relaxed)"));
    assert!(own.contains("own.is_some() && tgid(pid) == own"), "no record is no group");
}
