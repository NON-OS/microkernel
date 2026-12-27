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

//! A coder that gives back a change it already failed with is asked again
//! hotter: the first attempt cold, a retry warm, and once the task has
//! repeated a failed change, hotter still.

use agent_forge::forge::heat;

use crate::project::{config, run, script, BAD, GOOD};

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_that_repeats_a_failed_change_is_asked_hotter() {
    // Red, the same red again (a repeat), then the fix.
    let mut engine = script(&[BAD, BAD, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let coder: Vec<u32> =
        engine.warmth.iter().filter(|(m, _)| m == "coder").map(|(_, t)| *t).collect();
    assert_eq!(coder, [0, 700, 1000]);
    assert_eq!((heat(1, 3), heat(2, 0), heat(2, 1)), (0, 700, 1000));
}
