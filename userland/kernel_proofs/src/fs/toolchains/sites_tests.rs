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

//! Where the kernel sets and clears the vfs reader mark, and what the call
//! and the list read ask before they answer, read out of the kernel source.

use std::fs;
use std::path::Path;

use crate::proofs_8::transport_takeover::text::{between, code};

const MARKS: &str = include_str!("../../../../../src/fs/toolchains/marks.rs");
const CALL: &str = include_str!("../../../../../src/fs/toolchains/call.rs");
const LIST: &str = include_str!("../../../../../src/fs/toolchains/list.rs");
const READ: &str = include_str!("../../../../../src/hardware/block_device/read.rs");
const FINISH: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs"
);
const INSTALL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const TOKEN: &str = include_str!("../../../../../src/fs/vfs_capsule/reader.rs");
const FORGET: &str = include_str!("../../../../../src/process/exit/forget.rs");

/// The files under `dir`, relative to src/, whose code contains `needle`.
fn naming(dir: &Path, needle: &str, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).expect("src/ reads").flatten() {
        let p = e.path();
        if p.is_dir() {
            naming(&p, needle, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let text = fs::read_to_string(&p).expect("a source file");
            if code(&text).contains(&code(needle)) {
                let s = p.display().to_string();
                out.push(s[s.find("/src/").map_or(0, |i| i + 5)..].to_string());
            }
        }
    }
}

pub(super) fn files(needle: &str) -> Vec<String> {
    let mut out = Vec::new();
    naming(Path::new("../../src"), needle, &mut out);
    out.sort();
    out
}

#[test]
fn the_mark_is_stored_only_by_mark_vfs_and_forget_reader() {
    assert_eq!(files("VFS_READER"), ["fs/toolchains/marks.rs"]);
    let writes = [".store(", ".swap(", ".fetch_", ".compare_exchange"];
    for f in code(MARKS).split("fn").skip(1) {
        let name = f.split('(').next().unwrap_or("");
        let stores = writes.iter().any(|w| f.contains(&format!("VFS_READER{w}")));
        assert!(!stores || ["mark_vfs", "forget_reader"].contains(&name), "{name} stores the mark");
    }
}

#[test]
fn only_the_vfs_spawn_asks_for_the_mark_and_it_is_written_before_the_pid_runs() {
    assert_eq!(files("ToolchainReader::vfs("), ["fs/vfs_capsule/spawn.rs"]);
    let token = code(TOKEN);
    assert!(
        token.contains(&code("pub(crate) struct ToolchainReader(());")),
        "the token field is not private"
    );
    assert!(
        token.contains(&code("pub(super) const fn vfs() -> Self")),
        "the token is made outside vfs_capsule"
    );
    assert!(!token.contains("derive"), "the token can be copied");
    let callers = files("mark_vfs(");
    let want = [
        "fs/toolchains/marks.rs",
        "kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs",
    ];
    assert_eq!(callers, want);
    assert!(code(FINISH).contains(&code(
        "if start.toolchains.is_some() { crate::fs::toolchains::mark_vfs(pid); }"
    )));
    let finish = code(INSTALL);
    let at = |s: &str| finish.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    assert!(
        at("super::tool_finish::mark(&params.start, pid)?;")
            < at("crate::sched::add_to_run_queue(pid);")
    );
}

#[test]
fn the_mark_goes_when_its_pid_dies() {
    assert!(code(FORGET).contains(&code("crate::fs::toolchains::forget_reader(pid);")));
}

#[test]
fn the_call_checks_the_reader_before_it_reads_or_answers() {
    let c = code(CALL);
    let at = |s: &str| c.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let asked = at("if !reader(crate::hardware::broker::holder_of(pid)) { return ERRNO_PERM; }");
    assert!(asked < at("listed()") && asked < at("copy_to_user("));
}

#[test]
fn the_list_never_probes_and_reads_the_kept_disk_alone() {
    let list = code(LIST);
    assert!(list.contains(&code("use crate::hardware::block_device::{chosen, read_kept, tools};")));
    assert!(!list.contains("selected"), "the list read selects a disk");
    let kept = between(READ, "pub fn read_kept(", "pub(super) fn read_on(");
    let want = "pub fn read_kept(lba: u64, out: &mut [u8]) -> Result<(), BlockDeviceError> \
                { super::gone_said::note(read_on(super::kept::chosen().ok_or(BlockDeviceError::Dead)?, \
                lba, out)) }";
    assert_eq!(kept, code(want));
}
