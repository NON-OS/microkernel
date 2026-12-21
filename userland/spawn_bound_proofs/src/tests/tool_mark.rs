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

//! The wait of the boot self-test on each run (ADR 0006, the probe page),
//! run on a counted stand-in of the process table and the scheduler. The
//! runs themselves are run in tool_runs.rs; the kernel glue that hands them
//! the kernel is read from the source.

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

/// The kernel host: a start is the one start run_embedded_for_kernel makes,
/// a pid is alive when sys_pid_alive answers 1, the cc-test runs follow the
/// embedded cc-test, not a feature, and the scheduler is yielded to by the
/// wait alone.
#[test]
fn the_kernel_host_starts_reads_and_yields_as_the_kernel() {
    let code = flat(include_str!("../../../../src/userspace/init/tool_selftest.rs"));
    let run = flat(include_str!("../../../../src/userspace/tool_capsules/run.rs"));
    assert!(run.contains("pubfnrun_embedded_for_kernel(name:&[u8],argv:&[u8])->Result<u32,i64>{spawn(&embedded(name)?,argv,StartEnv::default(),StartedBy::Kernel)}"));
    for glue in [
        "->Result<u32,i64>{crate::userspace::tool_capsules::run_embedded_for_kernel(service,argv)}",
        "fnalive(&self,pid:u32)->bool{crate::syscall::microkernel::process::sys_pid_alive(pid)==1}",
        "fnyield_now(&self){crate::sched::yield_now();}",
        "letcc_test=crate::userspace::tool_capsules::embedded_elf(b\"tool.cc-test\").is_some();",
        "super::tool_runs::run_all(cc_test,&Kernel);",
    ] {
        assert_eq!(code.matches(glue).count(), 1, "{glue}");
    }
    assert!(!code.contains("cfg!("), "cc-test without nonos-dev-attest is not embedded");
    assert_eq!(code.matches("yield_now").count(), 2, "the kernel yields only when the wait asks");
}
