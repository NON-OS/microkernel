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

//! The Proofs screens by the keyboard and by the pointer: both reach every
//! page, both come back, and what is chosen is on the screen.

use nonos_app_skeleton::EventOutcome::{Close, Idle, Repaint};
use nonos_app_skeleton::InputKind::{ButtonDown, KeyDown, Wheel};
use nonos_app_skeleton::{InputEvent, InputKind, KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_HOME};
use nonos_app_skeleton::{KEY_PAGE_DOWN, KEY_TAB, KEY_UP};
use nonos_toolkit::widgets::text::width;

use crate::about::event::on_event;
use crate::about::section::{Section, SECTIONS};
use crate::about::state::State;
use crate::about::ui::hit::{at, Target};
use crate::about::ui::metrics::{frame, WIN_H, WIN_W};
use crate::about::ui::proofs::sizes::{pane, Sizes};
use crate::about::ui::proofs::{extent, lines};
use crate::about::ui::status_bar::{keys, Key};
use crate::about::view::View;
use crate::about_nav_tests::window;

fn event(kind: InputKind, code: u32, (x, y): (i32, i32), delta_y: i32) -> InputEvent {
    InputEvent { kind, flags: 0, code, x, y, delta_x: 0, delta_y, timestamp_ns: 0 }
}

fn key(s: &mut State, code: u32) -> nonos_app_skeleton::EventOutcome {
    on_event(s, event(KeyDown, code, (0, 0), 0))
}

fn click(s: &mut State, at: (i32, i32)) -> nonos_app_skeleton::EventOutcome {
    on_event(s, event(ButtonDown, 0, at, 0))
}

/// The middle of line `i` where it is drawn, or `None` when it is off.
fn line_at(s: &State, i: usize) -> Option<(i32, i32)> {
    let sizes = Sizes::of(s.fb_w, s.fb_h);
    let a = lines::area(&s.proofs, &pane(s.fb_w, s.fb_h, &sizes), &sizes);
    let y = a.y + lines::top(&s.proofs, i, &sizes) + sizes.row_h / 2;
    let p = ((a.x + a.w / 2) as i32, y as i32 - s.proofs.scroll as i32);
    (at(s, p.0, p.1) == Some(Target::Line(i))).then_some(p)
}

#[test]
fn enter_and_a_click_open_the_same_page_of_every_line() {
    for i in 0..11 {
        let (mut by_key, mut by_click) = (window(), window());
        for _ in 0..i {
            assert!(key(&mut by_key, KEY_DOWN) == Repaint);
        }
        assert_eq!(by_key.proofs.line, i);
        by_click.proofs.choose(i);
        by_click.reveal_line();
        let p = line_at(&by_key, i).expect("the chosen line is on the screen");
        assert_eq!(line_at(&by_click, i), Some(p));
        assert!(key(&mut by_key, KEY_ENTER) == Repaint && click(&mut by_click, p) == Repaint);
        assert_ne!(by_key.proofs.view, View::Board);
        assert_eq!(by_key.proofs.view, by_click.proofs.view, "line {i}");
    }
}

#[test]
fn escape_goes_out_one_page_at_a_time_and_then_closes() {
    let mut s = window();
    s.proofs.choose(5);
    key(&mut s, KEY_ENTER);
    key(&mut s, KEY_DOWN);
    key(&mut s, KEY_ENTER);
    assert!(matches!(s.proofs.view, View::Program(_)));
    for view in [View::Programs, View::Board] {
        assert!(key(&mut s, KEY_ESC) == Repaint);
        assert_eq!(s.proofs.view, view);
    }
    assert_eq!(s.proofs.line, 5);
    assert!(line_at(&s, 5).is_some(), "the line it was left on shows again");
    assert!(key(&mut s, KEY_ESC) == Close);
}

#[test]
fn the_keys_reach_both_ends_of_the_list() {
    let mut s = window();
    key(&mut s, KEY_END);
    assert_eq!(s.proofs.line, 10);
    assert!(line_at(&s, 10).is_some());
    assert!(key(&mut s, KEY_DOWN) == Idle);
    key(&mut s, KEY_HOME);
    assert_eq!((s.proofs.line, s.proofs.scroll), (0, 0));
    assert!(key(&mut s, KEY_UP) == Idle);
    key(&mut s, KEY_PAGE_DOWN);
    assert!(s.proofs.line > 1, "a page is more than a line");
}

#[test]
fn the_wheel_moves_the_list_and_stops_at_its_ends() {
    let mut s = window();
    (s.fb_w, s.fb_h) = (1060, 560);
    let sizes = Sizes::of(s.fb_w, s.fb_h);
    let (content, view) = extent(&s.proofs, &pane(s.fb_w, s.fb_h, &sizes), &sizes);
    assert!(content > view, "the board is longer than a small window");
    for delta in [-1, 1] {
        for _ in 0..200 {
            on_event(&mut s, event(Wheel, 0, (0, 0), delta));
        }
        assert!([0, content - view].contains(&s.proofs.scroll), "{}", s.proofs.scroll);
        assert_eq!(s.proofs.line, 0, "the wheel chooses nothing");
    }
}

#[test]
fn every_action_at_the_foot_answers_a_press_as_its_key_does() {
    for (k, r) in keys(&window()) {
        let mut s = window();
        let out = click(&mut s, ((r.x + r.w / 2) as i32, (r.y + r.h / 2) as i32));
        match k {
            Key::Open => assert_ne!(s.proofs.view, View::Board),
            Key::Again => assert_eq!(s.proofs.note, "Checking again"),
            Key::Code => assert_eq!(s.proofs.view, View::Code),
            Key::Next => assert!(s.section != Section::Proofs),
            Key::Back => assert!(out == Close),
            Key::Copy => assert!(!s.proofs.note.is_empty()),
            Key::Verify => assert_eq!(s.proofs.view, View::Live),
            Key::Change => assert_eq!(s.proofs.view, View::Board, "on the board X changes nothing"),
        }
    }
}

#[test]
fn while_this_boot_is_read_the_foot_offers_esc_alone() {
    let mut s = State::new();
    (s.fb_w, s.fb_h) = (WIN_W, WIN_H);
    assert!(s.proofs.board.is_none(), "nothing read yet");
    let shown: Vec<Key> = keys(&s).into_iter().map(|(k, _)| k).collect();
    assert_eq!(shown, [Key::Back]);
    assert!(keys(&window()).len() > 1, "once read, the board's keys come back");
}

#[test]
fn tab_goes_through_every_section_and_the_entry_of_the_proofs_leads_back() {
    let mut s = window();
    for _ in SECTIONS {
        key(&mut s, KEY_TAB);
    }
    assert!(s.section == Section::Proofs);
    key(&mut s, u32::from(b'q'));
    assert_eq!(s.proofs.view, View::Code);
    let (x, y) = crate::about_nav_tests::points(0)[4];
    assert!(click(&mut s, (x, y)) == Repaint);
    assert_eq!(s.proofs.view, View::Board);
}

#[test]
fn the_smallest_window_keeps_esc_and_the_time() {
    let mut s = window();
    (s.fb_w, s.fb_h) = (640, 480);
    s.proofs.note = "Checked at 10:00:00".into();
    let f = frame(640, 480);
    let shown = keys(&s);
    let (last, end) = shown.last().map(|(k, r)| (*k, r.x + r.w)).unwrap();
    assert_eq!(last, Key::Back);
    assert!(end + f.foot_gap + width(&s.proofs.note, f.foot_px) + f.foot_pad <= 640);
    s.proofs.note.clear();
    assert!(keys(&s).len() > shown.len(), "without a note there is room for more");
}
