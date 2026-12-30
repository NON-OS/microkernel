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

//! A pid that ended keeps no place in the mmap accounting (process/exit/
//! finalize.rs): a mapping call that finished after its teardown charged a
//! pid gone from the table, and a refused mapping named 20 MiB and more as
//! held by "gone".

const FINALIZE: &str = include_str!("../../../src/process/exit/finalize.rs");
const FORGET: &str = include_str!("../../../src/process/exit/forget.rs");
const RECORD: &str =
    include_str!("../../../src/syscall/microkernel/memory/accounting/record_mmap.rs");

#[test]
fn an_ended_pid_gives_its_place_up_once_no_cpu_runs_its_group() {
    let at = |s: &str| FINALIZE.find(s).unwrap_or_else(|| panic!("{s}"));
    let off_cpus = at("super::devices::release_if_last(pid, false, false)");
    let forget = at("crate::syscall::microkernel::memory::forget_unmaps(pid);");
    let removed = at("PROCESS_TABLE.terminate_process(pid)");
    assert!(off_cpus < forget && forget < removed, "after the last CPU, before the pid goes");
    assert!(
        FORGET.contains("crate::syscall::microkernel::memory::forget_unmaps(pid);"),
        "and at the teardown"
    );
    // A record takes a new place for a pid it does not find: why the second
    // forget is needed at all.
    assert!(RECORD.contains("find(|o| o.pid == 0)"));
}
