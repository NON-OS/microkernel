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

//! The lock of the capability core (`capabilities::held`) is a leaf. held.rs
//! takes no lock but its own; nothing under it in `capabilities::core`
//! takes one; and every call into it is a site read for what it holds,
//! none holding another lock. A new call site fails here until it is read
//! the same way and added.

use std::fs;
use std::path::{Path, PathBuf};

const ENTRIES: [&str; 5] = [
    "capabilities::held::open_process(",
    "capabilities::held::join_thread(",
    "capabilities::held::leave_process(",
    "capabilities::held::holds(",
    "capabilities::held::set_class_mask(",
];

/// (file, entry, what the caller holds at the call)
const REVIEWED: &[(&str, &str, &str)] = &[
    ("src/process/core/table/create.rs", "capabilities::held::open_process(", "nothing: after the table add"),
    ("src/process/core/table/pid.rs", "capabilities::held::holds(", "PID_ALLOC_LOCK from allocate_tid, nothing from the other callers of pid_taken; HELD never takes it"),
    ("src/process/core/table/thread_spawn.rs", "capabilities::held::join_thread(", "nothing: after the group join"),
    ("src/process/exit/finalize.rs", "capabilities::held::leave_process(", "nothing: release_names, from teardown and finalize"),
    ("src/process/caps/locked.rs", "capabilities::held::set_class_mask(", "caps' MUTATE, and from install_spawn the process table's read lock (with_process); HELD takes neither"),
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("readable source tree").flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn code(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with("//"))
}

#[test]
fn the_capability_core_lock_is_a_leaf_and_every_entry_is_reviewed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let held = fs::read_to_string(root.join("src/capabilities/held.rs")).expect("held.rs");
    let locks: Vec<&str> = code(&held).filter(|l| l.contains(".lock()")).collect();
    assert!(!locks.is_empty() && locks.iter().all(|l| l.contains("HELD.lock()")), "{locks:?}");
    let mut core = Vec::new();
    rust_files(&root.join("src/capabilities/core"), &mut core);
    for f in &core {
        let text = fs::read_to_string(f).expect("readable");
        assert!(
            !code(&text).any(|l| l.contains(".lock()") || l.contains("Mutex")),
            "{f:?} takes a lock"
        );
    }
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let mut found: Vec<(String, &str)> = Vec::new();
    for f in files {
        let rel =
            f.strip_prefix(&root).expect("under the root").to_string_lossy().replace('\\', "/");
        let text = fs::read_to_string(&f).expect("readable");
        for line in code(&text) {
            for e in ENTRIES {
                if line.contains(e) {
                    found.push((rel.clone(), e));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    let mut want: Vec<(String, &str)> =
        REVIEWED.iter().map(|(f, e, _)| (f.to_string(), *e)).collect();
    want.sort();
    assert_eq!(found, want, "a call into capabilities::held not yet read for lock order");
}
