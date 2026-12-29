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

//! A setup stuck on the same step says so at the first try and then
//! further apart, never more often than the bound once it is long stuck.

use crate::shell_actions::setup_said::{said_again, MOST};

#[test]
fn said_at_first_then_doubling_then_at_the_bound() {
    let said: Vec<u32> = (0..10_000).filter(|&r| said_again(r)).collect();
    assert_eq!(said, [0, 64, 128, 256, 512, 1024, 2048, 4096, 8192]);
    assert!(said_again(MOST * 30) && !said_again(MOST * 30 + 1));
}

#[test]
fn a_day_stuck_says_it_a_bounded_number_of_times() {
    // 250 ms a try: a day is 345600 tries.
    let day = 345_600u32;
    assert!((0..day).filter(|&r| said_again(r)).count() < 100);
}

#[test]
fn the_shell_says_the_line_whole_and_starts_again_on_a_new_step() {
    let src = include_str!("../../../capsule_desktop_shell/src/wait_for_setup.rs");
    assert!(src.contains(r#"[SHELL] setup stuck: {step} ({rounds} tries)\n"#), "ends its line");
    assert!(src.contains("if step != last {\n                    (last, rounds) = (step, 0);"));
}
