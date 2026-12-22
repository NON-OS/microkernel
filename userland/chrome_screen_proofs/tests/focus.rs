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

//! Keyboard focus over toolkit controls: it moves through the live controls
//! in layout order, wrapping at both ends and skipping a disabled one; only
//! the focused control's state is focused; activating it acts as a click;
//! and a control the app no longer lays out loses the focus.

use nonos_toolkit::widgets::{Controls, Rect, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Open,
    Share,
    Close,
}

fn rect(x: u32) -> Rect {
    Rect { x, y: 0, w: 40, h: 20 }
}

fn laid() -> Controls<Act> {
    let mut c = Controls::new();
    c.push(rect(0), Act::Open).push_disabled(rect(50), Act::Share).push(rect(100), Act::Close);
    c
}

#[test]
fn focus_walks_the_live_controls_and_wraps() {
    let mut c = laid();
    assert_eq!(c.focused(), None);
    assert_eq!(c.activate(), Step::Idle, "nothing focused, nothing acts");
    assert_eq!(c.focus_next(), Step::Repaint);
    assert_eq!(c.focused(), Some(Act::Open));
    c.focus_next();
    assert_eq!(c.focused(), Some(Act::Close), "the disabled control is skipped");
    c.focus_next();
    assert_eq!(c.focused(), Some(Act::Open), "wraps after the last");
    c.focus_prev();
    assert_eq!(c.focused(), Some(Act::Close), "wraps before the first");
    let mut fresh = laid();
    fresh.focus_prev();
    assert_eq!(fresh.focused(), Some(Act::Close), "back from nothing lands on the last");
}

#[test]
fn only_the_focused_control_draws_focused_and_activates() {
    let mut c = laid();
    c.focus_next();
    assert!(c.state(Act::Open).focused);
    assert!(!c.state(Act::Close).focused && !c.state(Act::Share).focused);
    assert_eq!(c.activate(), Step::Act(Act::Open));
    assert_eq!(c.blur(), Step::Repaint);
    assert!(!c.state(Act::Open).focused && c.activate() == Step::Idle);
}

#[test]
fn a_control_no_longer_laid_out_loses_the_focus() {
    let mut c = laid();
    c.focus_next();
    c.clear();
    c.push(rect(100), Act::Close);
    assert_eq!(c.focused(), None);
    assert!(!c.state(Act::Open).focused);
    c.focus_next();
    assert_eq!(c.focused(), Some(Act::Close));
}

#[test]
fn back_from_a_middle_control_is_the_one_before_it() {
    let mut c = Controls::new();
    c.push(rect(0), Act::Open).push(rect(50), Act::Share).push(rect(100), Act::Close);
    c.focus_prev();
    assert_eq!(c.focused(), Some(Act::Close));
    assert_eq!(c.focus_prev(), Step::Repaint);
    assert_eq!(c.focused(), Some(Act::Share));
    c.focus_prev();
    assert_eq!(c.focused(), Some(Act::Open));
}
