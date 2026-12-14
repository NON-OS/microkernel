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

//! The boot self-test of the embedded tools (ADR 0006, unit 7 of the plan):
//! each tool runs once with an argument that prints and exits without
//! reading stdin (`--version`, or `-h` for the getopts tool). The kernel is
//! the spawner, parented to init, so the output of the tool flows through
//! the debug sink onto the serial log, proving the whole run path end to
//! end. A marker frames the output of each tool so the boot log can be
//! asserted against. With cc-test built in, its two mark runs make one
//! probe call each (ADR 0006, the probe page): a tool the kernel starts
//! holds neither bit, so each ends by SIGSYS before an answer line. Each
//! run is waited on by its pid (tool_wait.rs) before the next starts.

use crate::sys::boot_log;

/// The service, the argument vector and the label of each run.
type Run = (&'static [u8], &'static [u8], &'static str);

const TESTS: &[Run] = &[
    (b"tool.grex", b"grex\0--version", "grex"),
    (b"tool.tokei", b"tokei\0--version", "tokei"),
    (b"tool.csview", b"csview\0--version", "csview"),
    (b"tool.pastel", b"pastel\0--version", "pastel"),
    (b"tool.jsonxf", b"jsonxf\0-h", "jsonxf"),
    (b"tool.huniq", b"huniq\0--version", "huniq"),
    (b"tool.dotenv-linter", b"dotenv-linter\0--version", "dotenv-linter"),
    #[cfg(feature = "nonos-capsule-cc-test")]
    (b"tool.cc-test", b"cc-test\0mark\0form", "cc-test mark form"),
    #[cfg(feature = "nonos-capsule-cc-test")]
    (b"tool.cc-test", b"cc-test\0mark\0sign", "cc-test mark sign"),
];

pub(super) fn run() {
    for (service, argv, label) in TESTS {
        boot_log::ok("TOOL-SELFTEST run", label);
        // The scheduler runs the tool to its end before the next one, so its
        // output is not interleaved and the name is free again.
        match crate::userspace::tool_capsules::run_embedded_for_kernel(service, argv) {
            Ok(pid) => {
                let alive = || crate::syscall::microkernel::process::sys_pid_alive(pid) == 1;
                if !super::tool_wait::ended(alive, crate::sched::yield_now) {
                    boot_log::error("TOOL-SELFTEST run did not end");
                }
            }
            Err(_) => boot_log::error("tool self-test spawn failed"),
        }
        boot_log::ok("TOOL-SELFTEST done", label);
    }
}
