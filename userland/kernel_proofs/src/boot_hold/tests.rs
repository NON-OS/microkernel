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

const MAIN: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_main.rs");
const INIT: &str = include_str!("../../../../src/sys/boot_log/init.rs");

#[test]
fn the_hold_runs_only_with_the_log_on_screen() {
    let gate = MAIN.find("if boot_log::on_screen() {").unwrap_or(usize::MAX);
    let wait = MAIN.find("< 2500 {").unwrap_or(usize::MAX);
    let init = MAIN.find("create_process(\"init\"").unwrap_or(usize::MAX);
    assert!(gate < usize::MAX && wait < usize::MAX && init < usize::MAX, "a piece is missing");
    assert!(gate < wait && wait < init, "the wait is inside the gate, before init");
    assert_eq!(MAIN.matches("< 2500").count(), 1, "one wait");
    assert!(INIT.contains("DISPLAY_ENABLED.load(Ordering::Acquire)"), "on_screen reads the flag");
}
