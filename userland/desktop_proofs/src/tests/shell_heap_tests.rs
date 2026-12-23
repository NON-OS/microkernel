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

use crate::back_refused::{BackRefused, Note, ASK_AGAIN_AFTER};

const WHOLE: &str = include_str!("../../../capsule_desktop_shell/src/render/whole_frame.rs");
const FRAME: &str = include_str!("../../../capsule_desktop_shell/src/render/chrome/frame.rs");

/* A shell short of memory, run for a thousand paints of a 4K desktop: its
 * back frame is refused. It used to ask the heap on every paint, and the
 * heap logged a refusal for each; and it said nothing of drawing on screen. */
#[test]
fn a_refused_back_frame_is_said_once_and_asked_for_rarely() {
    let words = FRAME_4K / 4;
    let mut r = BackRefused::default();
    let (mut asked, mut said) = (0, 0);
    for _ in 0..1000 {
        if r.ask(words) {
            asked += 1;
            said += usize::from(r.refused(words));
        }
    }
    assert_eq!(said, 1, "said once for the size");
    assert_eq!(asked, 1 + 1000 / ASK_AGAIN_AFTER as usize - usize::from(1000 % 256 == 0));
    assert!(asked <= 4, "asked {asked} times in 1000 paints");
}

#[test]
fn a_new_size_is_asked_for_at_once_and_said_again() {
    let mut r = BackRefused::default();
    assert!(r.ask(100) && r.refused(100));
    assert!(!r.ask(100), "the same size waits");
    assert!(r.ask(200), "another size is asked at once");
    assert!(r.refused(200), "and its refusal is said");
}

#[test]
fn a_frame_given_after_a_refusal_is_said_and_forgets_it() {
    let mut r = BackRefused::default();
    assert!(!r.given(), "a frame given with none refused says nothing");
    assert!(r.ask(100) && r.refused(100));
    for _ in 1..ASK_AGAIN_AFTER {
        assert!(!r.ask(100));
    }
    assert!(r.ask(100), "asked again after ASK_AGAIN_AFTER paints");
    assert!(r.given(), "the frame given is said");
    assert_eq!(r.take_note(), Note::Given);
    assert_eq!(r, BackRefused::default(), "and the refusal is forgotten");
}

#[test]
fn each_note_is_taken_once() {
    let mut r = BackRefused::default();
    assert_eq!(r.take_note(), Note::Nothing);
    r.refused(100);
    assert_eq!(r.take_note(), Note::Refused(100));
    assert_eq!(r.take_note(), Note::Nothing, "said once");
    r.refused(100);
    assert_eq!(r.take_note(), Note::Nothing, "the same size is not said again");
    r.given();
    assert_eq!(r.take_note(), Note::Given);
}

#[test]
fn the_paint_asks_through_the_refusal_and_says_both_ways() {
    let at = WHOLE.find("if row_words == 0 || !refused.ask(words) {").expect("asks first");
    let rest = &WHOLE[at..];
    assert!(rest.find("try_reserve_exact").unwrap() > 0);
    assert!(rest.contains("refused.refused(words);"));
    assert!(rest.contains("refused.given();"));
    assert!(FRAME.contains("say(refused.take_note());"));
    assert!(FRAME.contains("KiB: the desktop is drawn straight on the screen and may flicker"));
    assert!(FRAME.contains("a back frame again: the desktop is drawn off screen"));
}
