// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A test in a process of its own. The loader boots once, so its ledger has
//! no way back to an empty one; a test that fills it runs alone.

use std::process::Command;

const CHILD: &str = "BOOT_SCREEN_ALONE";

/// Run `f` as the test `name`, a path as the test harness prints it.
pub fn alone(name: &str, f: impl FnOnce()) {
    if std::env::var(CHILD).is_ok_and(|v| v == name) {
        return f();
    }
    let exe = std::env::current_exe().expect("this test");
    let out = Command::new(exe)
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, name)
        .output()
        .expect("the test started");
    let text = String::from_utf8_lossy(&out.stdout);
    let ran = text.contains("1 passed");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && ran, "{name}:\n{text}{err}");
}
