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

//! The record of a start, read and copied where the kernel reads and copies
//! it. The data part: the three data calls refuse a rooted caller, EPERM,
//! before any read. The thread part: a thread gets every field of the
//! record of its process save `sign_holder`, which a thread never holds
//! (adr/0006-clang-lld-image-bound-plan-mark.md).

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::Ordering;

use super::pcb_hold::LocalHold;
use super::{at, body, HOLD, LOCAL, THREAD};
use crate::security::local_build::start_rule::StartedBy;

const DATA: &[(&str, &str, &str)] = &[
    (
        "MkDataRead",
        include_str!("../../../../../src/syscall/microkernel/data/read.rs"),
        "pub fn sys_data_read(",
    ),
    (
        "MkDataStat",
        include_str!("../../../../../src/syscall/microkernel/data/stat.rs"),
        "pub fn sys_data_stat(",
    ),
    (
        "MkDataImportRead",
        include_str!("../../../../../src/syscall/microkernel/data/import_read.rs"),
        "pub fn sys_data_import_read(",
    ),
];

const GUARD: &str = "if crate::process::current_is_local_build() || \
                     crate::process::current_is_rooted() {\n        return ERRNO_PERM;";

/// The one field a thread does not get (plan, condition 1).
const NOT_COPIED: &str = "sign_holder";

#[test]
fn each_data_call_refuses_a_rooted_caller_before_any_read() {
    for (name, src, head) in DATA {
        let f = body(src, head);
        let guard = f.find(GUARD).unwrap_or_else(|| panic!("{name}: no rooted check"));
        let first = f.find("\n    let ").unwrap_or(usize::MAX);
        assert!(guard < first, "{name}: a read comes before the rooted check");
    }
}

/// The fields of `LocalHold`, read from its source.
fn fields() -> Vec<String> {
    let at_struct = at(HOLD, "pub struct LocalHold {");
    let block = &HOLD[at_struct..at_struct + HOLD[at_struct..].find("\n}\n").expect("end")];
    block
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.starts_with("//"))
        .map(|l| l.trim_start_matches("pub "))
        .filter_map(|l| l.split_once(':').map(|(n, _)| String::from(n)))
        .filter(|n| !n.contains(' '))
        .collect()
}

#[test]
fn a_thread_copies_every_field_of_the_record_save_sign_holder() {
    let spawn = body(THREAD, "pub fn spawn_thread_parked(");
    assert!(
        at(spawn, "super::super::local_build::inherit(&pcb, &parent);")
            < at(spawn, "PROCESS_TABLE.add(pcb);"),
        "a thread is published before it carries the record"
    );
    let inherit = body(LOCAL, "pub(super) fn inherit(");
    assert!(inherit.contains("thread.hold.inherit_from(&parent.hold);"), "{inherit}");
    let from = at(HOLD, "pub fn inherit_from(");
    let copy = &HOLD[from..from + HOLD[from..].find("\n    }\n").expect("end")];
    let names = fields();
    assert!(names.len() >= 2 && names.iter().any(|f| f == NOT_COPIED), "{names:?}");
    for f in names.iter().filter(|f| f.as_str() != NOT_COPIED) {
        assert!(copy.contains(&format!("self.{f}.")), "a thread misses {f}");
        assert!(copy.contains(&format!("parent.{f}.")), "{f} is not read off the process");
    }
    assert!(!copy.contains(NOT_COPIED), "a thread is handed the holder of its process");
    assert!(!inherit.contains(NOT_COPIED), "a thread is handed the holder of its process");
}

#[test]
fn a_thread_record_equals_that_of_its_process() {
    let process = LocalHold::unmarked();
    process.local_build.store(true, Ordering::Release);
    *process.file_root.lock() = Some(String::from("/tmp/cc/7.1"));
    process.tool.store(true, Ordering::Release);
    *process.started_by.lock() = Some(StartedBy::Caller);
    let thread = LocalHold::unmarked();
    thread.inherit_from(&process);
    assert!(thread.local_build.load(Ordering::Acquire));
    assert_eq!(thread.file_root.lock().as_deref(), Some("/tmp/cc/7.1"));
    assert!(thread.tool.load(Ordering::Acquire), "a thread of a tool is a tool");
    assert_eq!(*thread.started_by.lock(), Some(StartedBy::Caller));
}
