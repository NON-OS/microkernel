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

//! The rail of About: a click names the entry drawn under it, and a move
//! inside one entry asks for no repaint while a move onto the next asks for
//! one. The window the hover proofs feed is set up here.

use nonos_app_skeleton::EventOutcome::{self, Idle, Repaint};
use nonos_app_skeleton::InputEvent;
use nonos_app_skeleton::InputKind::{self, PointerAbs};

use crate::about::section::SECTIONS;
use crate::about::state::State;
use crate::about::ui::hit::{at, Target};
use crate::about::ui::hover::on_pointer;
use crate::about::ui::metrics::{frame, WIN_H, WIN_W};
use crate::about::ui::nav_geom::rect;

/// The window at the size it opens with, before anything was painted, as
/// the skeleton leaves it: built, then this boot read once the first frame
/// is up (App::after_first_frame).
pub(crate) fn window() -> State {
    let mut s = State::new();
    s.sample();
    (s.fb_w, s.fb_h) = (WIN_W, WIN_H);
    s
}

pub(crate) fn feed(s: &mut State, kind: InputKind, (x, y): (i32, i32)) -> Option<EventOutcome> {
    let (flags, code, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    on_pointer(s, &InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns })
}

/// The corners and then the centre of entry `i`'s drawn box.
pub(crate) fn points(i: usize) -> [(i32, i32); 5] {
    let r = rect(&frame(WIN_W, WIN_H), i);
    let (x0, y0) = (r.x as i32, r.y as i32);
    let (x1, y1) = (x0 + r.w as i32 - 1, y0 + r.h as i32 - 1);
    [(x0, y0), (x1, y0), (x0, y1), (x1, y1), ((x0 + x1) / 2, (y0 + y1) / 2)]
}

#[test]
fn a_click_anywhere_on_an_entry_names_the_entry_drawn_there() {
    let s = window();
    for (i, section) in SECTIONS.iter().enumerate() {
        let named = |&(x, y): &(i32, i32)| at(&s, x, y) == Some(Target::Nav(*section));
        assert!(points(i).iter().all(named), "entry {i}");
    }
    let (x, below) = points(SECTIONS.len() - 1)[2];
    assert_eq!(at(&s, x, below + 1), None, "below the last entry");
}

#[test]
fn a_move_inside_an_entry_repaints_nothing_and_one_onto_the_next_repaints() {
    let mut s = window();
    for i in 0..SECTIONS.len() - 1 {
        feed(&mut s, PointerAbs, points(i)[0]);
        assert_eq!(s.hover, Some(Target::Nav(SECTIONS[i])));
        assert!(feed(&mut s, PointerAbs, points(i)[4]) == Some(Idle));
        assert!(feed(&mut s, PointerAbs, points(i + 1)[0]) == Some(Repaint));
        assert_eq!(s.hover, Some(Target::Nav(SECTIONS[i + 1])));
    }
}

/// The window opens before this boot is read: the constructor asks no
/// kernel, registry or attestation service, and the board says it is
/// reading this boot; the first frame up, one sample fills it.
#[test]
fn the_window_opens_before_this_boot_is_read() {
    use crate::about_data::admission::Admission;
    let mut s = State::new();
    assert!(s.proofs.board.is_none() && s.proofs.facts.is_none(), "nothing sampled to open");
    assert_eq!((s.held, s.admission), (None, Admission::Unread));
    s.sample();
    assert!(s.proofs.board.is_some() && s.proofs.facts.is_some(), "sampled after the first frame");
    assert_ne!(s.admission, Admission::Unread);
}
