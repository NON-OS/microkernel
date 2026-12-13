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

//! The `[CAP-DENY]` lines of the mask of the install words (the mask page
//! of the ADR 0006 plan): `install_caps` returns the bits it took and each
//! of its three callers says them after its last fallible step, just
//! before the pid is queued, so a spawn refused at any step says none.

use super::{at, body, lines_with};

const INSTALL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const COPY: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs"
);
const LOCAL: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs"
);

#[test]
fn each_path_says_the_bits_taken_after_its_last_fallible_step() {
    let paths = [(INSTALL, "fn finish("), (COPY, "fn finish("), (LOCAL, "pub(super) fn finish(")];
    for (src, head) in paths {
        let f = body(src, head);
        let said =
            "install_caps::deny_lines(pid, taken);\n    crate::sched::add_to_run_queue(pid);";
        let last = f[..at(f, said)].rfind('?').expect("a fallible step");
        assert!(at(f, "let taken = super::install_caps::install_caps(") < last, "{head}");
        assert_eq!((f.matches("deny_lines(").count(), f.matches("taken").count()), (1, 2), "{f}");
    }
    assert_eq!(lines_with("deny_lines(").len(), 4, "a line written off the three paths");
}
