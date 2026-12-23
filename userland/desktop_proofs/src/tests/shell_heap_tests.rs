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
    const { assert!(SHELL_HEAP >= DEFAULT_HEAP + 2 * FRAME_4K) };
}

#[test]
fn the_shell_binds_its_heap_at_that_size() {
    assert!(MAIN.contains("if heap_init_sized(heap_size::SHELL_HEAP).is_err() {"));
    assert!(!MAIN.contains("heap_init()"));
}

/* With too little memory for a heap, the shell, the compositor, the window
 * manager and the login screen each ended with exit 1 and no word on the
 * log: the screen stayed black and nothing said why. Each now says it first,
 * in a line made without the heap; the shell, which holds no Debug in
 * an image without it, through its held-only line, as every line of it. */
#[test]
fn a_desktop_capsule_with_no_heap_says_so_before_it_ends() {
    for (who, main) in [
        ("[SHELL]", MAIN),
        ("[COMPOSITOR]", include_str!("../../../compositor/src/main.rs")),
        ("[WM]", include_str!("../../../capsule_wm/src/main.rs")),
        ("[LOGIN]", include_str!("../../../capsule_login/src/main.rs")),
    ] {
        let at = main.find(".is_err() {").unwrap_or_else(|| panic!("{who} checks its heap"));
        let then = &main[at..main[at..].find("mk_exit(1)").map(|e| at + e).expect("and ends")];
        assert!(then.contains("debug_line"), "{who} says nothing before it ends");
        assert!(then.contains(&format!("b\"{who} no memory for its heap: ")), "{who}'s words");
        assert!(then.contains("\\n\""), "{who}'s line ends in a newline");
    }
}
