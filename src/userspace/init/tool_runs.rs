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

//! The runs of the boot self-test of the embedded tools and their order
//! (tool_selftest.rs, ADR 0006, the probe page). Each tool runs once with
//! an argument that prints and exits without reading stdin (`--version`, or
//! `-h` for the getopts tool). With cc-test built in, its two mark runs make
//! one probe call each: a tool the kernel starts holds neither bit, so each
//! ends by SIGSYS before an answer line. Each run is waited on by its own
//! pid (tool_wait.rs) before the next starts, so the output of one is not
//! interleaved with the next and the name is free again.

use super::tool_wait::ended;

/// The service, the argument vector and the label of each run.
pub(super) type Run = (&'static [u8], &'static [u8], &'static str);

/// The runs of every self-test image.
const TOOLS: &[Run] = &[
    (b"tool.grex", b"grex\0--version", "grex"),
    (b"tool.tokei", b"tokei\0--version", "tokei"),
    (b"tool.csview", b"csview\0--version", "csview"),
    (b"tool.pastel", b"pastel\0--version", "pastel"),
    (b"tool.jsonxf", b"jsonxf\0-h", "jsonxf"),
    (b"tool.huniq", b"huniq\0--version", "huniq"),
    (b"tool.dotenv-linter", b"dotenv-linter\0--version", "dotenv-linter"),
    (b"tool.ripgrep", b"rg\0--version", "rg"),
    (b"tool.sd", b"sd\0--version", "sd"),
];

/// The two mark runs, in an image with cc-test built in only.
const MARKS: &[Run] = &[
    (b"tool.cc-test", b"cc-test\0mark\0form", "cc-test mark form"),
    (b"tool.cc-test", b"cc-test\0mark\0sign", "cc-test mark sign"),
];

/// What one run is started, waited on and told by.
pub(super) trait Host {
    /// Starts the service with the argument vector; the pid of the run.
    fn spawn(&self, service: &[u8], argv: &[u8]) -> Result<u32, i64>;
    fn alive(&self, pid: u32) -> bool;
    fn yield_now(&self);
    fn ok(&self, tag: &str, label: &str);
    fn error(&self, msg: &str);
}

/// The runs of an image, with cc-test built in or not, in order.
pub(super) fn runs(cc_test: bool) -> impl Iterator<Item = &'static Run> {
    let marks = if cc_test { MARKS.len() } else { 0 };
    TOOLS.iter().chain(MARKS[..marks].iter())
}

/// Every run, one after the other, each waited on by its pid.
pub(super) fn run_all(cc_test: bool, host: &impl Host) {
    for (service, argv, label) in runs(cc_test) {
        host.ok("TOOL-SELFTEST run", label);
        match host.spawn(service, argv) {
            Ok(pid) => {
                if !ended(|| host.alive(pid), || host.yield_now()) {
                    host.error("TOOL-SELFTEST run did not end");
                }
            }
            Err(_) => host.error("tool self-test spawn failed"),
        }
        host.ok("TOOL-SELFTEST done", label);
    }
}
