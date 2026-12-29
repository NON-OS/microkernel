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

//! App windows open when a display is pulled out or plugged in: each is kept
//! on the new canvas by the runner's own rule (app_skeleton
//! runner/canvas_rule.rs). Windows opened on a wide or tall canvas, at every
//! place a person can drag one to and at the sizes apps open at, are each
//! wholly on the narrower canvas after, title bar below the menubar, no
//! smaller than the runner's floor where the work area holds it, and a
//! window already on it is left where it was. A full-screen window takes the
//! new canvas's full-screen rect. Then the wiring is pinned: both loops look,
//! a minimised or dragged window is left, a window that shrinks is drawn whole
//! before it is shown, one on the dock is brought back the same way when it
//! is shown again, and a move leaves the focus where it was.

use nonos_app_skeleton::runner::canvas_rule::{back_on, full_on, Seen, LOOK_MS};
use nonos_app_skeleton::runner::chrome::{full_screen, work_area};
use nonos_app_skeleton::runner::min_size::floor;

const WIDE: [(u32, u32); 3] = [(3840, 1080), (1920, 2160), (3840, 2160)];
const LEFT: [(u32, u32); 4] = [(1920, 1080), (1024, 768), (1280, 720), (1366, 768)];
/// Sizes apps open at: Files, Settings, a Terminal, the process manager.
const OPENED: [(u32, u32); 4] = [(960, 640), (720, 560), (800, 500), (1400, 900)];
/// Dock bands: none, and the shell's.
const BANDS: [u32; 2] = [0, 72];

fn inside((x, y, w, h): (u32, u32, u32, u32), (cw, ch): (u32, u32)) -> bool {
    x + w <= cw && y + h <= ch
}

#[test]
fn every_window_is_back_on_the_display_that_is_left() {
    let mut moved = 0;
    for from in WIDE {
        for to in LEFT {
            for band in BANDS {
                let (_, top, aw, ah) = work_area(to.0, to.1, band);
                for opened in OPENED {
                    for gx in 0..8 {
                        for gy in 0..6 {
                            let (w, h) = (opened.0.min(from.0), opened.1.min(from.1));
                            let x = (from.0 - w) * gx / 7;
                            let y = (top + (from.1 - h - top) * gy / 5).min(from.1 - h);
                            let rect = (x, y, w, h);
                            let at = format!("{rect:?} {from:?}->{to:?} band {band}");
                            let Some(r) =
                                back_on(rect, floor(opened.0, opened.1), to.0, to.1, band)
                            else {
                                assert!(inside(rect, to), "{at}: off the display, left there");
                                continue;
                            };
                            moved += 1;
                            assert!(!inside(rect, to), "{at}: on the display, yet moved");
                            assert!(inside(r, to), "{at}: still off it at {r:?}");
                            assert!(r.1 >= top.min(y), "{at}: title bar under the menubar");
                            assert!(r.1 + r.3 <= top + ah, "{at}: over the dock's band at {r:?}");
                            assert!(r.2 <= aw && r.3 <= ah, "{at}: larger than the work area");
                            let (fw, fh) = floor(opened.0, opened.1);
                            assert!(
                                r.2 >= fw.min(aw) && r.3 >= fh.min(ah),
                                "{at}: below the floor"
                            );
                            if w <= aw && h <= ah {
                                assert_eq!((r.2, r.3), (w, h), "{at}: shrunk when it fitted");
                            }
                            let again = back_on(r, floor(opened.0, opened.1), to.0, to.1, band);
                            assert_eq!(again, None, "{at}: moved again from {r:?}");
                        }
                    }
                }
            }
        }
    }
    assert!(moved > 500, "only {moved} windows had to move");
}

#[test]
fn a_window_on_a_display_plugged_in_stays_where_it_is() {
    for to in WIDE {
        for from in LEFT {
            for opened in OPENED {
                let (w, h) = (opened.0.min(from.0), opened.1.min(from.1 - 40));
                let rect = (from.0 - w, from.1 - h, w, h);
                assert_eq!(
                    back_on(rect, floor(opened.0, opened.1), to.0, to.1, 72),
                    None,
                    "{rect:?} {to:?}"
                );
            }
        }
    }
}

#[test]
fn a_full_screen_window_takes_the_new_canvas() {
    for (from, to) in WIDE.iter().flat_map(|f| LEFT.iter().map(move |t| (*f, *t))) {
        let was = full_screen(from.0, from.1);
        assert_eq!(full_on(was, to.0, to.1), Some(full_screen(to.0, to.1)), "{from:?}->{to:?}");
        assert_eq!(full_on(full_screen(to.0, to.1), to.0, to.1), None, "{to:?}: left");
        let back = full_screen(to.0, to.1);
        // As tall and wider: a display plugged in beside it, which it does
        // not take (a_full_screen_window_keeps_its_display_when_one_is_plugged_in).
        let grows = (from.1 != to.1).then_some(was);
        assert_eq!(full_on(back, from.0, from.1), grows, "{to:?}->{from:?}");
    }
    assert_eq!(full_on((0, 0, 10, 10), 0, 0), None, "no canvas, no move");
    assert_eq!(back_on((5000, 0, 10, 10), (10, 10), 0, 0, 0), None, "no canvas, no move");
}

/// Extended, a display plugged in lies to the right of the first and the
/// canvas grows wider at the same height: a window filling the first keeps
/// filling it alone, and keeps it when the display is pulled out again. A
/// canvas that changes height, as a new scale gives it, is filled again.
#[test]
fn a_full_screen_window_keeps_its_display_when_one_is_plugged_in() {
    for first in LEFT {
        let full = full_screen(first.0, first.1);
        for second in [first.0, 1280, 2560] {
            let beside = (first.0 + second, first.1);
            assert_eq!(full_on(full, beside.0, beside.1), None, "{first:?} + {second}: plugged in");
            assert_eq!(full_on(full, first.0, first.1), None, "{first:?}: pulled out");
        }
        let scaled = (first.0 * 5 / 4, first.1 * 5 / 4);
        assert_eq!(full_on(full, scaled.0, scaled.1), Some(full_screen(scaled.0, scaled.1)));
        let lower = (first.0 * 4 / 5, first.1 * 4 / 5);
        assert_eq!(full_on(full, lower.0, lower.1), Some(full_screen(lower.0, lower.1)));
    }
    // Filling both, as the button gives it there, the second pulled out.
    let both = full_screen(3840, 1080);
    assert_eq!(full_on(both, 1920, 1080), Some(full_screen(1920, 1080)));
    // A window that does not fill the first display is not taken for one.
    let (x, y, w, h) = full_screen(1920, 1080);
    assert_eq!(full_on((x, y, w, h - 1), 3840, 1080), Some(full_screen(3840, 1080)));
    assert_eq!(full_on((x + 1, y, w, h), 3840, 1080), Some(full_screen(3840, 1080)));
}

#[test]
fn the_canvas_is_asked_every_look_and_the_first_answer_moves_nothing() {
    let mut s = Seen::new(1000);
    assert!(!s.due(1000 + LOOK_MS - 1));
    assert!(s.due(1000 + LOOK_MS));
    assert!(s.due(999), "a clock that went back asks at once");
    assert!(!s.saw(3000, (3840, 1080)), "the first answer is the canvas it opened on");
    assert!(!s.due(3000 + LOOK_MS - 1));
    assert!(!s.saw(5000, (3840, 1080)));
    assert!(s.saw(7000, (1920, 1080)), "pulled out");
    assert!(!s.saw(9000, (1920, 1080)));
    s.unanswered(11_000);
    assert!(!s.due(11_000 + LOOK_MS - 1), "unanswered, asked after the wait");
    assert!(s.saw(13_000, (3840, 1080)), "plugged back in");
}

const FOLLOW: &str = include_str!("../../app_skeleton/src/runner/display_follow.rs");
const BRING: &str = include_str!("../../app_skeleton/src/runner/bring_back.rs");
const RESTORE: &str = include_str!("../../app_skeleton/src/runner/window_ops/restore.rs");
const WM_MOVE: &str = include_str!("../../capsule_wm/src/server/handlers/window_move.rs");
const FRAME_LOOP: &str = include_str!("../../app_skeleton/src/runner/frame_loop.rs");
const RUN_LOOP: &str = include_str!("../../app_skeleton/src/runner/run_loop.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn both_loops_follow_the_display_and_a_shrunk_window_is_drawn_first() {
    for src in [FRAME_LOOP, RUN_LOOP] {
        at(src, "display_follow::follow_display(");
    }
    at(FOLLOW, "|| booted.minimized || booted.drag.active");
    assert!(at(FOLLOW, "target(") < at(FOLLOW, "bring_to("), "placed by the rule, then shown");
    let bring = &BRING[at(BRING, "fn bring_to")..at(BRING, "fn move_to")];
    assert!(
        at(bring, "(to.2, to.3) == (b.width, b.height)") < at(bring, "resize_to("),
        "a new size is drawn"
    );
    let shrink = &BRING[at(BRING, "fn resize_to")..];
    assert!(at(shrink, "reopen(") < at(shrink, "wm::window_place("), "drawn before told");
    let mv = &BRING[at(BRING, "fn move_to")..at(BRING, "fn resize_to")];
    assert!(at(mv, "scene_submit(") < at(mv, "wm::window_move("), "shown before told");
    assert!(at(mv, "is_err()") < at(mv, "booted.binding.x"), "a refused move keeps the place");
}

/// A window on the dock while its display was pulled out comes back from
/// the dock the same way, shrunk and drawn whole if it must, never shown at
/// a place past the new edge; and raised once shown.
#[test]
fn a_window_on_the_dock_comes_back_onto_the_display_that_is_left() {
    let show = &RESTORE[at(RESTORE, "fn scene_submit")..at(RESTORE, "fn wm_raise")];
    assert!(at(show, "display_info(") < at(show, "target("), "the canvas as it is now");
    assert!(at(show, "target(") < at(show, "bring_to("), "placed by the rule, then shown");
    assert!(
        at(show, "bring_to(") < at(show, "compositor::scene_submit("),
        "left where it was only when it fits"
    );
    let target = &BRING[at(BRING, "fn target")..at(BRING, "fn bring_to")];
    assert!(
        target.contains("back_on(") && target.contains("full_on("),
        "the rule of an open window"
    );
}

/// Bringing a window back moves it and nothing more: the window manager
/// takes the place and keeps its focus, so the window a person was in is
/// still the one keys go to.
#[test]
fn a_window_brought_back_keeps_its_focus() {
    let handle = &WM_MOVE[at(WM_MOVE, "pub fn handle")..];
    assert!(!handle.contains("focus"), "a move leaves focus where it was");
    assert!(at(handle, "clamp_to_display(") > 0, "and the place is kept on the display");
}
