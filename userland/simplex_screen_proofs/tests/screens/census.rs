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

//! The mount held to the window's own list of modules: each module of
//! ui/mod.rs is mounted, but the ones that call other programs.

const MOD_RS: &str = include_str!("../../../capsule_simplex_ui/src/ui/mod.rs");
const MOUNT: &str = include_str!("../../src/ui_mount.rs");

/// The modules that call the kernel, the core or another window.
const NOT_MOUNTED: [&str; 5] = ["app", "event", "notify", "pump", "start"];

#[test]
fn the_mount_names_each_painting_module_of_the_window_once() {
    let declared: Vec<&str> = MOD_RS
        .lines()
        .filter_map(|l| l.strip_prefix("mod ")?.strip_suffix(';'))
        .filter(|m| !NOT_MOUNTED.contains(m))
        .collect();
    let mounted: Vec<&str> =
        MOUNT.lines().filter_map(|l| l.strip_prefix("pub mod ")?.strip_suffix(';')).collect();
    assert_eq!(mounted, declared);
}
