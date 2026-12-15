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

//! The boot self-test of the embedded tools (ADR 0006, unit 7 of the plan),
//! run by the kernel: the runs, their order and the wait on each are in
//! tool_runs.rs; this file starts, waits and tells through the kernel. The
//! kernel is the spawner, parented to init, so the output of a tool flows
//! through the debug sink onto the serial log, framed by a marker the boot
//! log can be asserted against.

use crate::sys::boot_log;

/// The kernel as the host of the self-test.
struct Kernel;

impl super::tool_runs::Host for Kernel {
    fn spawn(&self, service: &[u8], argv: &[u8]) -> Result<u32, i64> {
        crate::userspace::tool_capsules::run_embedded_for_kernel(service, argv)
    }

    fn alive(&self, pid: u32) -> bool {
        crate::syscall::microkernel::process::sys_pid_alive(pid) == 1
    }

    fn yield_now(&self) {
        crate::sched::yield_now();
    }

    fn ok(&self, tag: &str, label: &str) {
        boot_log::ok(tag, label);
    }

    fn error(&self, msg: &str) {
        boot_log::error(msg);
    }
}

/// The mark runs follow the embedded cc-test itself, which a kernel holds
/// with nonos-dev-attest alone, not the feature of cc-test.
pub(super) fn run() {
    let cc_test = crate::userspace::tool_capsules::embedded_elf(b"tool.cc-test").is_some();
    super::tool_runs::run_all(cc_test, &Kernel);
}
