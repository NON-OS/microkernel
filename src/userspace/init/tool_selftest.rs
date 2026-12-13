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
//! asserted against.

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
];

pub(super) fn run() {
    for (service, argv, label) in TESTS {
        boot_log::ok("TOOL-SELFTEST run", label);
        if crate::userspace::tool_capsules::run_embedded_for_kernel(service, argv).is_err() {
            boot_log::error("tool self-test spawn failed");
        }
        // Let the scheduler run the tool to completion before the next one, so
        // its output is not interleaved and the port is free again.
        for _ in 0..4000 {
            crate::sched::yield_now();
        }
        boot_log::ok("TOOL-SELFTEST done", label);
    }
}
