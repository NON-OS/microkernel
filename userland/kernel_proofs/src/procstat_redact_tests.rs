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

//! What MkProcStat shows of a process to a caller that may not see all,
//! read from src/syscall/microkernel as it ships: of every field of a row
//! (procstat_entry.rs), only its number, state, name, priority, age and
//! parent stay; every other is zeroed by `visible` (procstat_redact.rs),
//! unless the row is the caller's own, one it hosts as a foreign
//! supervisor, or the caller holds AttestRead or ProcessControl. A field
//! added to a row is neither until it is placed here.

const ENTRY: &str = include_str!("../../../src/syscall/microkernel/procstat_entry.rs");
const REDACT: &str = include_str!("../../../src/syscall/microkernel/procstat_redact.rs");
const STAT: &str = include_str!("../../../src/syscall/microkernel/procstat.rs");

/// What any caller sees of any process, and the padding.
const SHOWN: [&str; 9] =
    ["pid", "state", "name_len", "priority", "uptime_ms", "name", "ppid", "_pad2", "_pad3"];

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    &src[at..at + src[at..].find("\n}\n").expect("no end")]
}

/// The fields of the row, in order.
fn fields() -> Vec<String> {
    let s = &ENTRY[ENTRY.find("pub struct ProcStatEntry {").expect("the row")..];
    let s = &s[..s.find("\n    }").expect("its end")];
    s.lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("pub "))
        .filter_map(|l| l.split_once(':'))
        .map(|(name, _)| name.trim().to_string())
        .filter(|n| !n.starts_with("struct"))
        .collect()
}

/// The fields `visible` zeroes.
fn zeroed() -> Vec<String> {
    body(REDACT, "pub(super) fn visible(")
        .lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("e.")?.strip_suffix(" = 0;"))
        .map(str::to_string)
        .collect()
}

#[test]
fn every_field_is_shown_to_all_or_zeroed() {
    let (all, zero) = (fields(), zeroed());
    assert!(all.len() > SHOWN.len(), "{all:?}");
    for f in &all {
        let shown = SHOWN.contains(&f.as_str());
        assert!(shown != zero.contains(f), "{f}: shown to all {shown}, zeroed {}", !shown);
    }
    for f in zero.iter().map(String::as_str).chain(SHOWN) {
        assert!(all.iter().any(|a| a == f), "{f} is no field of the row");
    }
}

#[test]
fn a_row_is_shown_whole_only_to_its_own_its_supervisor_or_a_holder() {
    let v = body(REDACT, "pub(super) fn visible(");
    assert!(v.contains("if all || e.pid == caller || hosts {\n        return e;"));
    assert!(
        v.contains("caller != 0 && crate::process::foreign::supervisor_of(e.pid) == Some(caller)")
    );
    let all = body(REDACT, "pub(super) fn sees_all(");
    assert!(all.contains("token.is_valid()"));
    assert!(all.contains(
        "(token.grants(Capability::AttestRead) || token.grants(Capability::ProcessControl))"
    ));
}

#[test]
fn every_row_written_is_passed_through_visible() {
    let call = body(STAT, "pub fn sys_proc_stat(");
    assert_eq!(call.matches("write_user_value(dst,").count(), 1);
    assert!(call.contains("write_user_value(dst, &visible(entry_for(*pid, now_ms), caller, all))"));
}
