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

//! The two mark runs of the boot self-test and its wait on each run (ADR
//! 0006, the probe page). The wait is run on a counted stand-in of the
//! process table and the scheduler; the glue is read from the source.

use crate::tool_wait::{ended, MAX_YIELDS};
use core::cell::Cell;

/// A run alive for `lives` reads of its pid: whether the wait saw it end,
/// and the yields it made.
fn wait_for(lives: u32) -> (bool, u32) {
    let (reads, yields) = (Cell::new(0u32), Cell::new(0u32));
    let alive = || {
        reads.set(reads.get() + 1);
        reads.get() <= lives
    };
    (ended(alive, || yields.set(yields.get() + 1)), yields.get())
}

#[test]
fn the_wait_ends_with_the_run_and_yields_no_more() {
    assert_eq!(wait_for(0), (true, 0), "an ended run is not waited on");
    assert_eq!(wait_for(1), (true, 1));
    assert_eq!(wait_for(4_000), (true, 4_000), "past the fixed yields of before");
    assert_eq!(wait_for(MAX_YIELDS), (true, MAX_YIELDS), "an end seen at the last read");
}

#[test]
fn a_run_that_never_ends_is_told_after_64000_yields() {
    assert_eq!(MAX_YIELDS, 64_000);
    assert_eq!(wait_for(MAX_YIELDS + 1), (false, MAX_YIELDS));
    assert_eq!(wait_for(u32::MAX), (false, MAX_YIELDS));
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Both mark runs are in TESTS under the feature of cc-test, each started
/// by the kernel (the one start run_embedded_for_kernel makes), and every
/// run is waited on by its pid, never by fixed yields.
#[test]
fn both_mark_runs_are_kernel_starts_each_waited_on_by_its_pid() {
    let code = flat(include_str!("../../../../src/userspace/init/tool_selftest.rs"));
    for word in ["form", "sign"] {
        let entry = format!(
            "#[cfg(feature=\"nonos-capsule-cc-test\")](b\"tool.cc-test\",b\"cc-test\\0mark\\0{word}\",\"cc-testmark{word}\"),"
        );
        assert_eq!(code.matches(&entry).count(), 1, "the mark {word} run");
    }
    let run = flat(include_str!("../../../../src/userspace/tool_capsules/run.rs"));
    assert!(run.contains("pubfnrun_embedded_for_kernel(name:&[u8],argv:&[u8])->Result<u32,i64>{spawn(&embedded(name)?,argv,StartedBy::Kernel)}"));
    let wait = "matchcrate::userspace::tool_capsules::run_embedded_for_kernel(service,argv){";
    let pid = "Ok(pid)=>{letalive=||crate::syscall::microkernel::process::sys_pid_alive(pid)==1;\
               if!super::tool_wait::ended(alive,crate::sched::yield_now){boot_log::error(\"TOOL-SELFTESTrundidnotend\");}}";
    assert!(code.contains(&format!("{wait}{pid}")), "each run waited on by its pid");
    assert!(!code.contains("for_in0..4000") && !code.contains("4000"), "no fixed yields");
    assert_eq!(code.matches("yield_now").count(), 1, "the scheduler is yielded to by the wait alone");
}
