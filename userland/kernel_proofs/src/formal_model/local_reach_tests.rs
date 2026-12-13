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

//! What a program this machine built reaches in the kernel, held as a rule
//! over the whole syscall table, so a call added later cannot widen it
//! unnoticed. A local build holds at most LOCAL_CEILING (CoreExec, IPC,
//! Memory, FileSystem; security::local_build::rules) and reaches files
//! through the file service alone, below its root. So every call the table
//! opens to the ceiling because of FileSystem must refuse a local build in
//! its handler, and that handler is named here and checked.

use alloc::string::String;
use alloc::vec::Vec;

use super::lean_table::{abi_syscalls, cap_table};
use crate::security::local_build_rules::rules;

/// Each FileSystem-gated call inside the ceiling, and its handler, which
/// must refuse a local build before anything else. MkDataImportRead asks
/// StoreWrite too, outside the ceiling, and its handler refuses a local
/// build as well.
const GUARDED: &[(&str, &str)] = &[
    ("MkDataRead", include_str!("../../../../src/syscall/microkernel/data/read.rs")),
    ("MkDataStat", include_str!("../../../../src/syscall/microkernel/data/stat.rs")),
];

/// The calls that need FileSystem and are no file access: MkFileRoot only
/// answers where a process is held (it asks IPC; listed for when it would
/// not).
const NOT_FILES: &[&str] = &["MkFileRoot"];

#[test]
fn every_file_call_the_ceiling_reaches_refuses_a_local_build() {
    let names: Vec<(u64, String)> = abi_syscalls();
    let name = |nr: u64| names.iter().find(|(n, _)| *n == nr).map(|(_, s)| s.clone()).unwrap();
    let ceiling = rules::LOCAL_CEILING;
    let without = ceiling & !rules::FILE_SYSTEM;
    let mut by_files: Vec<String> = cap_table()
        .iter()
        .filter(|(_, r)| r.eval(ceiling, false) && !r.eval(without, false))
        .map(|(nr, _)| name(*nr))
        .filter(|n| !NOT_FILES.contains(&n.as_str()))
        .collect();
    by_files.sort();
    let mut guarded: Vec<String> = GUARDED.iter().map(|(n, _)| String::from(*n)).collect();
    guarded.sort();
    assert_eq!(
        by_files, guarded,
        "a call FileSystem opens to a local build: route it through vfs, or refuse \
         crate::process::current_is_local_build() in its handler and list it here"
    );
    for (n, src) in GUARDED {
        let body = &src[src.find("pub fn sys_").expect("a handler")..];
        let guard = body
            .find("if crate::process::current_is_local_build()")
            .unwrap_or_else(|| panic!("{n} does not refuse a local build"));
        let line = &body[guard..guard + body[guard..].find('\n').unwrap_or(0)];
        assert!(
            (line == "if crate::process::current_is_local_build() {"
                || line
                    == "if crate::process::current_is_local_build() \
                        || crate::process::current_is_rooted() {")
                && body[guard + line.len()..].starts_with("\n        return ERRNO_PERM;"),
            "{n} does not refuse a local build"
        );
        assert!(
            guard < body.find("\n    let ").unwrap_or(usize::MAX),
            "{n}: the refusal comes first"
        );
    }
}
