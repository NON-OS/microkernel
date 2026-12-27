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

//! The mount flags and the ordinary device handles inside a task.

use std::time::Duration;

use super::box_tests::in_box;
use crate::scratch::Scratch;

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_private_device_directory_is_read_only() {
    let scratch = Scratch::new("device-mount");
    let script = "printf ok >/dev/null && findmnt -n -o VFS-OPTIONS -M /dev";
    let ran = in_box(&scratch, script, Duration::from_secs(20));
    assert!(ran.passed(), "{}", ran.output);
    let flags: Vec<_> = ran.output.trim().split(',').collect();
    for required in ["ro", "nosuid", "nodev", "noexec"] {
        assert!(flags.contains(&required), "missing {required} in {flags:?}");
    }
}
