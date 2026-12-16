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

//! The shell keeps a back frame for the desk and one for the chrome
//! (render/chrome/frame.rs), and its heap must hold both at 4K beside what
//! it used before; the 16 MiB default refused each one at that size.

use crate::shell_heap_size::{FRAME_4K, SHELL_HEAP};

const MAIN: &str = include_str!("../../../capsule_desktop_shell/src/main.rs");
const DEFAULT_HEAP: usize = 16 * 1024 * 1024;

#[test]
fn a_4k_frame_is_the_one_the_refusals_named() {
    // `[HEAP] refused 33177600 B` on every paint of a 4K run.
    assert_eq!(FRAME_4K, 33_177_600);
}

#[test]
fn both_back_frames_fit_at_4k_beside_the_old_heap() {
    assert!(SHELL_HEAP >= DEFAULT_HEAP + 2 * FRAME_4K, "{SHELL_HEAP}");
}

#[test]
fn the_shell_binds_its_heap_at_that_size() {
    assert!(MAIN.contains("if heap_init_sized(heap_size::SHELL_HEAP).is_err() {"));
    assert!(!MAIN.contains("heap_init()"));
}
