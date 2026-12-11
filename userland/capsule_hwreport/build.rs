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

// The commit the build line names of the report, as capsule_about takes it.

use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rustc-env=HWREPORT_GIT_SHA={}", sha());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=NONOS_BUILD_SHA");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
}

fn sha() -> String {
    for var in ["NONOS_BUILD_SHA", "GITHUB_SHA"] {
        if let Ok(s) = env::var(var) {
            if !s.trim().is_empty() {
                return s.trim().chars().take(12).collect();
            }
        }
    }
    Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}
